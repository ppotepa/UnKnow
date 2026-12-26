//! No dead ends (packet OF, switches `ladder` and `repair`; docs/dialogs/organic.md).
//!
//! The ladder is for a question with no ready answer: (1) a partial answer from what the resident holds on
//! the topic (where a named person was last seen), (2) who would know ("Ask the smith."), from the trades of
//! the town, (3) a question back that narrows it ("Do you mean the mayor?"), (4) only then "I don't know.",
//! worded by character. Repair names the trouble: "What is a pen?", "A what?", "Which one?", "Who?", "The
//! bakery, you said?". Nothing is invented: a trade is named only when someone of it lives in the town.
use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Register};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};

use super::me::Me;
use super::Said;
use crate::speech::Ground;

#[derive(Clone, Copy)]
pub struct Lad<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// The last line this resident said in this talk.
    pub again: Option<&'a SpeechPlan>,
}

/// The concept the language has for a trade of the town.
pub fn trade_concept(trade: &str) -> Option<Concept> {
    crate::concepts::eng_of_trade(trade).filter(|&c| c != Concept::Newcomer)
}

/// The trade whose business a thing or a place is.
fn trade_of_topic(c: Concept) -> Option<&'static str> {
    use Concept::*;
    Some(match c {
        Iron | Anvil | Axe | Knife | Spear | Bow | Hammer | Tool | Stone | Fire => "smith",
        Wood | Plank | Saw | Table | Bench | Door | Wall | Roof | Tree | Forest | Workshop | Rope => "carpenter",
        Wheat | Field | Farm | Milk | Egg | Apple | Grain | Seed | Spade | Harvest | Mill => "farmer",
        Bread | Meal | Food | Fish | Meat | Inn | Room | Bed | Hunger => "host",
        Bag | Basket | Candle | Letter | Shop | Salt | Cloth | Paper | Price | Coin => "keeper",
        Shrine | Altar | Guard => "warden",
        _ => return None,
    })
}

fn has_wide_claims(a: &Lad) -> bool {
    crate::answers::hush::held_of(&a.g.soc.minds, a.me).any(|h| h.claim.is_wide())
}

fn trade_of_topic_for(a: &Lad, c: Concept) -> Option<&'static str> {
    if has_wide_claims(a) {
        let sold_by = lingua::mcl::dict::related(c.mcl(), lingua::mcl::dict::Rel::SoldBy);
        if let Some(known) = sold_by
            .iter()
            .flat_map(|&tc| crate::concepts::trades_of_mcl(tc).iter().copied())
            .find(|&t| lives(a, t) || a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.trade == t))
        {
            return Some(known);
        }
        if let Some(first) = sold_by.iter().flat_map(|&tc| crate::concepts::trades_of_mcl(tc).iter().copied()).next() {
            return Some(first);
        }
    }
    trade_of_topic(c)
}

pub(crate) const GENERIC: [Concept; 10] =
    [Concept::Person, Concept::Thing, Concept::Place, Concept::Town, Concept::Help, Concept::Work, Concept::Job, Concept::News, Concept::Man, Concept::Woman];

/// What a question is about: a name, and a kind of thing. A verb kept in a role (the inner verb of "want to buy" sits
/// in `thing`) is what is done, not what the question is about, so the search goes on to the other roles.
fn topic(c: &Content) -> (Option<String>, Option<Concept>) {
    let roles = [&c.agent, &c.patient, &c.thing, &c.owner, &c.place];
    let name = roles.iter().find_map(|a| if let Arg::Name(n) = a { Some(n.clone()) } else { None });
    let kind = roles.iter().find_map(|a| match a {
        Arg::Thing { concept, .. } if !GENERIC.contains(concept) && !concept.is_verb() => Some(*concept),
        _ => None,
    });
    (name, kind)
}

fn lives(a: &Lad, trade: &str) -> bool {
    if !has_wide_claims(a) {
        return a.g.sim.world().people.iter().any(|p| p.id != a.me && p.trade == trade);
    }
    if a.g
        .sim
        .world()
        .people
        .iter()
        .any(|p| p.id != a.me && p.trade == trade && a.g.soc.minds.relation(a.me, p.id).familiarity > 0)
    {
        return true;
    }
    let Some(want_tc) = crate::concepts::mcl_of_trade(trade) else { return false };
    crate::answers::hush::held_of(&a.g.soc.minds, a.me).any(|h| {
        if !h.claim.is_wide() {
            return false;
        }
        let m = h.claim.message();
        let Some(lingua::mcl::Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
        if attrs.negative || lingua::mcl::legend::name_of(*concept) != "Be" {
            return false;
        }
        let other_person = roles.iter().any(|(r, id)| {
            *r == lingua::mcl::Role::Theme
                && matches!(
                    m.nodes.get(usize::from(id.0)),
                    Some(lingua::mcl::Node::En(lingua::mcl::Ent::Person(pid))) if *pid != a.me.0
                )
        });
        let same_trade = roles.iter().any(|(r, id)| {
            *r == lingua::mcl::Role::Quality
                && matches!(
                    m.nodes.get(usize::from(id.0)),
                    Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept: tc, .. })) if *tc == want_tc
                )
        });
        other_person && same_trade
    })
}

/// "I don't know.", worded by character: a reserved one says it shortly, a talker warmly.
pub fn dont_know(a: &Lad) -> SpeechPlan {
    let reg = match Me::of(a.me, a.asker, a.now, a.g) {
        Some(m) if m.reserved() => Register::Curt,
        Some(m) if m.talkative() && a.reg == Register::Plain => Register::Warm,
        _ => a.reg,
    };
    super::nonanswer::not_known(None, reg)
}

/// A yes-or-no question about an event nothing else answered ("Did I give a loaf?", "Am I buying bread?"): the honest
/// answer is "I don't know.", not a referral to a trade, which answers where, who and what of a thing (packet O6). None
/// for a question of a state (to be, to have, to know, to want, to need, to cost, to own) and for any other act.
pub fn unknown_event(a: &Lad, act: Act, c: Option<&Content>) -> Option<SpeechPlan> {
    let c = c?;
    let event = act == Act::AskIf
        && c.pred.is_verb()
        && !matches!(c.pred, Concept::Be | Concept::Have | Concept::Know | Concept::Want | Concept::Need | Concept::Cost | Concept::Own);
    // Of what it does itself a resident does not doubt aloud ("I don't know if I ..."): the bare words stand.
    let mine = [&c.agent, &c.patient, &c.thing, &c.owner].into_iter().any(|x| *x == Arg::Addressee);
    event.then(|| if mine { dont_know(a) } else { not_known_asked(a, act, Some(c)) })
}

/// "I don't know who buys pots.": the question itself under a not-knowing, the bare words where it cannot be said back.
pub(crate) fn not_known_asked(a: &Lad, act: Act, c: Option<&Content>) -> SpeechPlan {
    c.and_then(|c| not_known(a, act, c)).unwrap_or_else(|| dont_know(a))
}

/// Packet Z2b: a question about what lies far (the king, the capital, the sea, the mountains, dragons) that nobody here
/// answers is sent to one who trades, since traders travel: "Ask the stallkeeper." Only a trade somebody of the town
/// has (`lives`), and never the trade of the one who answers; else none, and the ladder goes on as before. Asked with the
/// switch `canon` only (`reply.rs`).
pub fn far_referral(a: &Lad, c: &Content) -> Option<SpeechPlan> {
    const FAR: [Concept; 5] = [Concept::King, Concept::Capital, Concept::Sea, Concept::Mountains, Concept::Dragon];
    let far = [&c.agent, &c.patient, &c.thing, &c.owner, &c.place]
        .into_iter()
        .any(|x| matches!(x, Arg::Thing { concept, .. } if FAR.contains(concept)));
    if !far {
        return None;
    }
    let own = a.g.sim.world().people.get(a.me.index()).map(|p| p.trade.as_str());
    let trade = ["stallkeeper", "keeper"].into_iter().find(|t| Some(*t) != own && lives(a, t))?;
    let t = trade_concept(trade)?;
    Some(Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(t)).command().register(a.reg).said())
}

/// The answer to a question nothing else answered: the first rung of the ladder that holds.
pub fn ladder(a: &Lad, act: Act, c: Option<&Content>) -> SpeechPlan {
    let Some(c) = c else {
        // "Really?" with nothing said before it: what is meant is asked
        // a "when" with nothing else stays bare: no one asks "the day" of nothing
        return match act {
            Act::AskIf => super::nonanswer::not_followed(None, a.reg),
            Act::AskWh(Wh::When) => dont_know(a),
            _ => unknown_slot(a, act, None),
        };
    };
    // a question of which is the most cannot be said back: the bare not-known
    let ranked = c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(|m| m.nodes.iter()
        .any(|n| matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { qualities, .. }) if !qualities.is_empty()))
        && m.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Asked))));
    if ranked {
        return dont_know(a);
    }
    // "When should I go?": the time is the speaker's own to pick, and no day is asked after.
    if act == Act::AskWh(Wh::When) && c.agent == Arg::Speaker && c.pred == Concept::Go && !crate::reply::reaction::in_the_past(c) {
        return dont_know(a);
    }
    let (name, kind) = topic(c);
    // (1) a named person, asked where they are: where they were last seen, as far as it is held. Where they were seen
    // answers no other question about them ("Does she have family?", "Where does he live?").
    let whereabouts = (act == Act::AskWh(Wh::Where) && c.pred == Concept::Be)
        || (act == Act::AskIf && (c.place != Arg::None || (c.pred == Concept::Be && c.quality.is_none())));
    if let Some(n) = name.as_ref().filter(|_| whereabouts) {
        let ask = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
        if let Some(p) = super::place::person(&ask, n).filter(|p| p.certainty != Certainty::DontKnow) {
            return p;
        }
        // Resolve the complete name in exactly the same way as person().
        // Falling back to its first word here would point to a namesake.
        let world = a.g.sim.world();
        let known = crate::hear::met(&world.people, &a.g.soc.minds, a.me);
        if let Some(p) = known(n).filter(|&id| id != a.me).and_then(|id| world.people.get(id.index())) {
            if let Some(t) = trade_concept(&p.trade).filter(|_| lives(a, &p.trade)) {
                return Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(t)).command().register(a.reg).said();
            }
        }
    }
    // a place of a trade asked after: the shop of the baker, or that `me` knows none
    if act == Act::AskWh(Wh::Where) {
        if let Some(concept) = match &c.agent {
            Arg::Thing { concept, .. } => Some(*concept),
            _ => None,
        } {
            if let Some(trade) = crate::concepts::trades_of_mcl(concept.mcl())
                .first()
                .copied()
                .filter(|&t| trade_concept(t) == Some(concept))
            {
                let ask = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
                return super::place::trade_where(&ask, concept, &[trade]);
            }
        }
    }
    // (2) who would know
    // what is asked of the kind of place one works at is not sent elsewhere
    let ours = kind.is_some_and(|k| {
        let world = a.g.sim.world();
        world.people.get(a.me.index()).is_some_and(|p| crate::concepts::place_kinds_of_mcl(k.mcl()).contains(&world.place(p.work).kind))
    });
    let referable = referable(act, c) && !ours;
    if let Some(trade) = kind.filter(|_| referable).and_then(|k| trade_of_topic_for(a, k)) {
        let own = a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.trade == trade);
        if !own && lives(a, trade) {
            if let Some(t) = trade_concept(trade) {
                return Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(t)).command().register(a.reg).said();
            }
        }
    }
    // (2b) a trade `me` knows nobody of: the keeper, the warden or the host (if known) may know
    if let Some(trade) = kind.filter(|_| referable).and_then(|k| trade_of_topic_for(a, k)) {
        let own = has_wide_claims(a) && a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.trade == trade);
        if !own && !lives(a, trade) {
            let might = ["keeper", "warden", "host", "clerk"].into_iter().find(|t| *t != trade && lives(a, t) && a.g.sim.world().people.get(a.me.index()).is_none_or(|p| p.trade != *t));
            if let Some(t) = might.and_then(trade_concept) {
                return Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(t)).command().register(a.reg).said();
            }
        }
    }
    // (3) a question back, once: not when the last line said was one, and only about what can be had
    let asked_back = a.again.is_some_and(|p| matches!(p.utt.act, Act::Clarify | Act::AskIf | Act::AskWh(_)));
    // Only a line of dealing (a typed trade act: having, selling, buying, a price): what a ware is for or made of is not an offer.
    let dealing = crate::speech::typed_trade::classify(act, Some(c)).is_some();
    if !asked_back && dealing {
        if let Some(k) = kind.filter(|&k| can_be_had(k)) {
            return Say::new(Act::AskIf, Concept::Want).agent(Np::Addressee).thing(Np::The(k)).register(Register::Plain).said();
        }
    }
    // (4) the question itself, under "I don't know"
    // Who a person is, asked by their name: the name is not what is unknown, so no slot is named.
    let named = act == Act::AskWh(Wh::Who) && [&c.agent, &c.thing, &c.patient].into_iter().any(|x| matches!(x, Arg::Name(_)));
    // Who is at a place is a person, and the question said back would ask what is there: the bare line says nothing wrong.
    if act == Act::AskWh(Wh::Who) && c.pred == Concept::Be && matches!(c.place, Arg::Thing { .. } | Arg::Name(_)) {
        return dont_know(a);
    }
    not_known(a, act, c).unwrap_or_else(|| if named { dont_know(a) } else { unknown_slot(a, act, Some(c)) })
}

/// "I don't know the place.": a question whose asked slot nobody fills, and that cannot be said back whole, is
/// answered by naming the slot. The bare "I don't know." stands for a question of no slot the language has a word for
/// (why, how many, what, how).
pub(crate) fn unknown_slot(a: &Lad, act: Act, c: Option<&Content>) -> SpeechPlan {
    let bare = dont_know(a);
    let slot = match act {
        // "Who owes you money?" asks no name, and "How long ...?" no price.
        Act::AskWh(Wh::Who) if c.is_some_and(|c| !matches!(c.pred, Concept::Be | Concept::Name)) => return bare,
        Act::AskWh(Wh::HowMuch) if !c.is_some_and(|c| c.pred == Concept::Cost) => return bare,
        Act::AskWh(Wh::Who) => Concept::Name,
        Act::AskWh(Wh::Where) => Concept::Place,
        Act::AskWh(Wh::When) => Concept::Day,
        Act::AskWh(Wh::HowMuch) => Concept::Price,
        _ => return bare,
    };
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::The(slot)).no().register(bare.register).said()
}

/// Whether another could answer the line: a question of where, who or what of a thing, or whether there is one. Not a
/// statement, not why or when, not how a thing is or what the visitor should do, and not a line of which a part was not
/// taken in.
fn referable(act: Act, c: &Content) -> bool {
    use lingua::mcl::{Ent, Node};
    // what is asked of the one asked themselves they know best, and what names nothing at all is no topic of a trade
    let line = crate::speech::default_tongue().heard(&lingua::speech_plan::Reading { utt: lingua::speech_plan::Utterance { act, content: Some(c.clone()), cue: None }, confidence: 100, certainty: Certainty::Sure }).0;
    let names = |e: &Ent| matches!(e, Ent::Desc { .. } | Ent::Kind(_) | Ent::Name(_) | Ent::Person(_) | Ent::Place(_) | Ent::Thing(_) | Ent::Entry(_));
    if line.nodes.contains(&Node::En(Ent::Addressee)) || !line.nodes.iter().any(|n| matches!(n, Node::En(e) if names(e))) {
        return false;
    }
    // who was seen to do a thing once ("Who saw the cart?", "Who took it?") is for a witness to tell, but who made it is known by the trade
    let once = |n: &Node| matches!(n, Node::Ev { concept, attrs, .. } if matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) && lingua::mcl::legend::name_of(*concept) != "Make");
    if act == Act::AskWh(Wh::Who) && line.nodes.first().is_some_and(once) {
        return false;
    }
    // a thing here that is pointed at ("the key on your belt") is known by those about it, not by a trade; but who does something to it,
    // and where it comes from ("Who can fix my axe?", "Where does the salt come from?"), is what the trade itself answers
    let this = |n: &Node| matches!(n, Node::En(Ent::Desc { concept, given: true, .. }) if lingua::mcl::legend::get(*concept).is_some_and(|e| e.class == lingua::mcl::legend::Class::Thing));
    let done = matches!(act, Act::AskWh(Wh::Who | Wh::Where)) && matches!(line.nodes.first(), Some(Node::Ev { concept, .. }) if !lingua::mcl::implied::is_state(*concept));
    if matches!(act, Act::AskWh(_)) && !done && line.nodes.iter().any(this) {
        return false;
    }
    let unread = c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(|m| m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Unknown))));
    // How a time is ("Is it going to be a dry week?") and how long a thing stays as it is no trade knows.
    let untold = c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(|m| {
        use lingua::mcl::{implied, legend, Role};
        let of = |id: &lingua::mcl::NodeId| match m.nodes.get(usize::from(id.0)) {
            Some(Node::En(Ent::Desc { concept, .. })) => legend::get(*concept),
            _ => None,
        };
        matches!(m.nodes.first(), Some(Node::Ev { concept, roles, .. }) if implied::is_state(*concept) && roles.iter().any(|(r, id)| match r {
            Role::Theme | Role::Quality => of(id).is_some_and(|e| e.class == legend::Class::Time),
            Role::Time => of(id).is_some_and(|e| e.name == "Duration"),
            _ => false,
        }))
    });
    if untold {
        return false;
    }
    match act {
        Act::AskWh(Wh::Why | Wh::When) => false,
        // who or what is at a place is seen there, not known by a trade
        Act::AskWh(_) => !(c.pred == Concept::Be && matches!(c.place, Arg::Thing { .. } | Arg::Name(_))),
        Act::AskIf => !unread && c.quality.is_none() && c.pred != Concept::Want,
        Act::Request => true,
        _ => false,
    }
}

/// Whether a kind of thing is one a person can hold or buy: a thing or a material of the legend, never a person, an animal, a
/// place, a time, a feeling or a trade ("Do you want the wolf?" is no question). Every concept has a legend class, so the
/// class alone decides.
pub(crate) fn can_be_had(k: Concept) -> bool {
    use lingua::mcl::legend::{get, Class};
    matches!(get(k.mcl()).map(|e| e.class), Some(Class::Thing | Class::Material))
}

/// A deed, a state or an idea ("theft", "healing"): no ware, so nobody is said to be out of it. An animal or a place is a
/// thing one can be without ("I don't have a horse.").
pub(crate) fn no_ware(k: Concept) -> bool {
    use lingua::mcl::legend::{get, Class};
    matches!(get(k.mcl()).map(|e| e.class), Some(Class::Event | Class::Feeling | Class::Quality | Class::Time | Class::Skill | Class::Need | Class::Relation))
}

/// "I don't know where the boar is.": the question under a denial of knowing, said as the speaker is wont to say it. None for a
/// question with no content and for one the language cannot carry whole; the bare "I don't know." stands then.
fn not_known(a: &Lad, act: Act, c: &Content) -> Option<SpeechPlan> {
    let bare = dont_know(a);
    // The question is said back by the one asked: the one asked is "I" and the one who asked is "you".
    let c = &c.turned();
    // A question the clause carries whole as a message ("Is the forest dangerous?") is doubted as that message: the
    // clause fields hold no place or quality of the data.
    if let (Act::AskIf, Some(m)) = (act, c.frame.as_ref().and_then(|f| f.message.as_deref())) {
        if !c.neg && lingua::say::doubtable(m) {
            let mut doubt = m.clone();
            doubt.act = lingua::mcl::Act::Assert;
            doubt.certainty = lingua::mcl::Certainty::DontKnow;
            doubt.source = lingua::mcl::Source::None;
            if let Some(plan) = crate::speech::default_tongue().plan_of(&doubt, bare.register) {
                return Some(SpeechPlan { certainty: Certainty::DontKnow, ..plan });
            }
        }
    }
    super::nonanswer::question_not_known(act, c).map(|p| SpeechPlan { register: bare.register, ..p })
}

/// "Who needs a hand?" with nothing held: no one.
pub fn nobody_needs(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Need).agent(Np::Name("nobody".into())).thing(Np::Bare(Concept::Help)).register(reg).said()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use know::fx::{Belief, GistForms};
    use lingua::speech_plan::LanguageContext;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Evidence, Gist, Moment, Params, Pos, Sheet, Site, Skill, Temperament, Who};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
    }

    fn town() -> Town {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let visitor = PersonId(world.people.len() as u32);
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand::outdoors(visitor, Pos::new(0, 0)));
        Town { sim, soc, projects: Projects::new(), stands }
    }

    fn say(t: &Town, me: PersonId, act: Act, c: Option<&Content>, again: Option<&SpeechPlan>) -> String {
        let _ = crate::answer::old_composer();
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let a = Lad { me, asker: PersonId(t.sim.world().people.len() as u32), now: GameTime(40_000), reg: Register::Plain, g: &g, again };
        crate::test_tongue::tongue().realize(&ladder(&a, act, c), &LanguageContext::everything()).text
    }

    #[test]
    fn a_yes_or_no_question_about_an_event_is_not_a_referral() {
        let t = town();
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let a = Lad { me: PersonId(0), asker: PersonId(t.sim.world().people.len() as u32), now: GameTime(40_000), reg: Register::Plain, g: &g, again: None };
        let give = Content::new(Concept::Give);
        let said = unknown_event(&a, Act::AskIf, Some(&give)).map(|p| crate::test_tongue::tongue().realize(&p, &LanguageContext::everything()).text);
        assert!(said.as_deref().is_some_and(|s| s.contains("know") && !s.contains("Ask")), "{said:?}");
        assert!(unknown_event(&a, Act::AskWh(Wh::Where), Some(&give)).is_none());
        assert!(unknown_event(&a, Act::AskIf, Some(&Content::new(Concept::Be))).is_none());
        assert!(unknown_event(&a, Act::AskIf, None).is_none());
    }

    #[test]
    fn an_event_not_known_is_said_back_and_ones_own_doing_is_not_doubted() {
        let t = town();
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let a = Lad { me: PersonId(0), asker: PersonId(t.sim.world().people.len() as u32), now: GameTime(40_000), reg: Register::Plain, g: &g, again: None };
        let said = |agent: Arg| {
            let mut c = Content::new(Concept::Sell);
            c.agent = agent;
            c.thing = Arg::Thing { concept: Concept::Bread, det: lingua::marks::Det::Bare, referent: None };
            unknown_event(&a, Act::AskIf, Some(&c)).map(|p| crate::test_tongue::tongue().realize(&p, &LanguageContext::everything()).text)
        };
        let other = said(Arg::Name("Bes".into())).expect("an event");
        assert!(other.contains("Bes") && other.contains("bread"), "{other}");
        let mine = said(Arg::Addressee).expect("an event");
        assert!(mine.contains("know") && !mine.contains("bread"), "{mine}");
    }

    fn about(k: Concept) -> Content {
        let mut c = Content::new(Concept::Sell);
        c.agent = Arg::Unknown;
        c.thing = Arg::Thing { concept: k, det: lingua::marks::Det::Bare, referent: None };
        c
    }

    #[test]
    fn rung_two_names_a_trade_that_lives_in_the_town_and_not_one_that_does_not() {
        let t = town();
        let me = PersonId(0);
        let host = t.sim.world().people[0].trade.clone();
        assert_eq!(host, "host");
        assert!(say(&t, me, Act::AskWh(Wh::Who), Some(&about(Concept::Iron)), None).to_lowercase().ends_with("ask the smith?") || say(&t, me, Act::AskWh(Wh::Who), Some(&about(Concept::Iron)), None) == "Ask the smith.");
        assert!(say(&t, me, Act::AskWh(Wh::Who), Some(&about(Concept::Wood)), None).to_lowercase().contains("ask the carpenter"));
        // a resident never sends one to oneself: a host asked about bread asks back or says nothing
        assert_ne!(say(&t, me, Act::AskWh(Wh::Who), Some(&about(Concept::Inn)), None), "Can you ask the host?");
        assert!(!say(&t, me, Act::AskWh(Wh::Who), Some(&about(Concept::Inn)), None).to_lowercase().contains("ask the host"));
    }

    #[test]
    fn rung_three_asks_back_once_then_rung_four() {
        let t = town();
        let me = PersonId(0);
        let c = about(Concept::Book);
        let mut mine = c.clone();
        mine.agent = Arg::Addressee;
        assert_eq!(say(&t, me, Act::AskIf, Some(&mine), None), "Do you want the book?");
        let back = Say::new(Act::AskIf, Concept::Want).agent(Np::Addressee).thing(Np::The(Concept::Book)).plan();
        assert_eq!(say(&t, me, Act::AskWh(Wh::Who), Some(&c), Some(&back)), "I don't know who sells books.");
        assert_eq!(say(&t, me, Act::AskWh(Wh::Who), None, None), "I don't know the name.");
        // "Really?" with nothing said before it asks what is meant
        assert_eq!(say(&t, me, Act::AskIf, None, None), "What do you mean?");
    }

    fn asked(pred: Concept, agent: Arg, place: Arg) -> Content {
        let mut c = Content::new(pred);
        c.agent = agent;
        c.place = place;
        c
    }

    #[test]
    fn rung_four_names_the_question_it_cannot_answer() {
        let t = town();
        let me = PersonId(0);
        let boar = Arg::Thing { concept: Concept::Boar, det: lingua::marks::Det::The, referent: None };
        let where_boar = asked(Concept::Be, boar, Arg::Asked);
        assert_eq!(say(&t, me, Act::AskWh(Wh::Where), Some(&where_boar), None), "I don't know where the boar is.");
        // a time asked for is named as any other role; a "when" with nothing else stays bare
        let mut attack = asked(Concept::Attack, Arg::Addressee, Arg::None);
        attack.patient = Arg::Speaker;
        attack.time = lingua::marks::Time::Earlier;
        assert_eq!(say(&t, me, Act::AskWh(Wh::When), Some(&attack), None), "I don't know when I attacked you.");
        assert_eq!(say(&t, me, Act::AskWh(Wh::When), None, None), "I don't know.");
        // a kind that cannot be had is not asked back about
        let mut wolf = about(Concept::Wolf);
        wolf.pred = Concept::Be;
        assert!(!say(&t, me, Act::AskWh(Wh::What), Some(&wolf), None).contains("Do you want"));
        let smith_is_here = asked(Concept::Be, Arg::Thing { concept: Concept::Smith, det: lingua::marks::Det::The, referent: None }, Arg::Thing { concept: Concept::Inn, det: lingua::marks::Det::The, referent: None });
        // a yes-or-no question is held in doubt, in the words of the speaker's register
        let doubt = say(&t, me, Act::AskIf, Some(&smith_is_here), None);
        assert!(doubt.contains("the smith is at the inn") && !doubt.contains("Do you"), "{doubt}");
    }

    #[test]
    fn rung_one_is_what_is_held_of_a_named_person() {
        let mut t = town();
        let me = PersonId(0);
        let (other, first) = t
            .sim
            .world()
            .people
            .iter()
            .find_map(|p| {
                let first = p.name.split_whitespace().next()?.to_string();
                let one = t.sim.world().people.iter().filter(|q| q.name.split_whitespace().next() == Some(first.as_str())).count() == 1;
                (p.id != me && one).then(|| (p.id, first))
            })
            .expect("a resident with a name of its own");
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Name(first);
        t.soc.minds.adjust(me, other, 30, 0, 0);
        let inn = t.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").clone();
        let claim = Gist::new("Live").agent(Who::Person(other)).at(Site::At(inn.id)).on(Moment::Day(0));
        t.soc.minds.learn(me, Belief { claim, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: GameTime(0), worn: 0 });
        t.stands.retain(|s| s.who != other);
        let said = say(&t, me, Act::AskIf, Some(&c), None);
        assert!(said.to_lowercase().contains(&inn.name.to_lowercase()), "{said}");
        let Arg::Name(first) = c.agent else { unreachable!() };
        c.agent = Arg::Name(format!("{first} Unheard"));
        let miss = say(&t, me, Act::AskWh(Wh::Who), Some(&c), None);
        assert_eq!(miss, "I don't know.", "must not locate or refer to a namesake");
    }


}

/// Whether the last line the resident said is the question back of the ladder's third rung.
pub fn asked_question_back(again: Option<&SpeechPlan>) -> bool {
    again.is_some_and(|p| {
        p.utt.act == Act::AskIf && crate::line::has_pred(p, &[Concept::Want]) && crate::line::agent_is_addressee(p) && crate::line::thing_concept(p).is_some()
    })
}

/// "Yes." or "No." to the question back: yes is answered from the world (the price and so the offer when the
/// resident holds the thing, who would know, or that it has none); no is closed shortly ("Never mind.").
pub fn answer_back(a: &Lad, yes: bool) -> Option<SpeechPlan> {
    let last = a.again?;
    let concept = crate::line::thing_concept(last)?;
    if !yes {
        return Some(Say::new(Act::Exclaim, Concept::Be).agent(Np::Third(2)).quality(lingua::marks::Quality::Fine).register(a.reg).said());
    }
    if let Some(p) = held_price(a, concept) {
        return Some(p);
    }
    let mut k = Content::new(Concept::Sell);
    k.agent = Arg::Unknown;
    k.thing = Arg::Thing { concept, det: lingua::marks::Det::Bare, referent: None };
    // the question is now narrowed, so the ladder answers it without asking back again
    let again = Say::bare(Act::Clarify).plan();
    let said = ladder(&Lad { again: Some(&again), ..*a }, Act::AskWh(Wh::Who), Some(&k));
    // nobody to send to: not "I don't know." but that it has none
    if said.certainty == Certainty::DontKnow && a.g.living.is_some() {
        // "I don't have things." says nothing: of an unnamed thing the no is bare
        if concept == Concept::Thing {
            return Some(Say::bare(Act::Refuse).register(a.reg).said());
        }
        return Some(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).no().register(a.reg).said());
    }
    Some(said)
}

/// What the resident holds of the thing asked back about: the price it asks (said as a price, which is the
/// offer: the answer to it opens the sale), or that it does not sell it.
fn held_price(a: &Lad, concept: Concept) -> Option<SpeechPlan> {
    use crate::reply::{kind_for, own_things};
    let kind = kind_for(concept, a.me, a.g, true)?;
    let (id, _) = *own_things(a.g, a.me, kind).first()?;
    let stock: u32 = own_things(a.g, a.me, kind).iter().map(|m| u32::from(m.1)).sum();
    let coins = match crate::reply::item_of(kind) {
        Some(item) => overmind::ask(item, 1, u16::try_from(stock).unwrap_or(u16::MAX), a.g.soc.minds.relation(a.me, a.asker), a.g.sim.tension(a.me)),
        None if kind == world::things::Kind::Grain && stock >= 1 => Some(crate::reply::GRAIN_UNIT),
        None if kind == world::things::Kind::Flour && stock >= 1 => Some(if a.g.soc.minds.relation(a.me, a.asker).liking >= 10 { crate::reply::FLOUR_NEIGHBOUR } else { crate::reply::FLOUR_OTHER }),
        None => None,
    };
    let the = Np::Det(concept, lingua::marks::Det::The, Some(id.0));
    Some(match coins {
        Some(c) => Say::new(Act::Assert, Concept::Cost).thing(the).coins(c).register(crate::reply::direct(a.reg)).said(),
        None => Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(the).no().register(crate::reply::direct(a.reg)).said(),
    })
}
