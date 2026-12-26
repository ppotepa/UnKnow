//! Inference from what is said (packet OH, docs/dialogs/organic.md): a state the speaker says of themself ("Today
//! I'm exhausted.") is a need, and the one who hears it offers what it knows of. The table is `data/infer.txt`
//! (words, what the reader gives, the offer); an offer is the answer of an existing builder (`answers/place.rs`,
//! `answers/own.rs`, `reply.rs` `work_step`) to the question the need stands for, so nothing is said that the
//! resident does not hold. With nothing to offer the resident sympathises. Only `Organic.infer` reaches this.
use kernel::PersonId;
use lingua::say::Say;
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det, Quality, Register};
use lingua::mcl::{legend, Ent, Message, Node, NodeId, Op, Role, Tense};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};

use crate::answers;
use crate::reply::Trade;
use crate::speech::Ground;

/// What is offered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Offer {
    /// Where to sleep: the inn, by name.
    Sleep,
    /// Where to eat: the inn, else the shop.
    Eat,
    /// The way: where the speaker is, and the square.
    Way,
    /// Work: who needs a hand, else who may know of work.
    Work,
    /// Shelter and a fire: the inn.
    Shelter,
    /// Who can help: the acolyte's place, else the shrine.
    Help,
    /// Who is who: who the resident is.
    Who,
}

/// What of the speaker's words the reader gives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sign {
    Quality(Quality),
    /// "I have no coins."
    NoCoins,
    /// "I want to eat.": a wish to do the act, of nothing in particular.
    Wish(Concept),
}

/// One row of the table.
pub(crate) struct Row {
    #[cfg_attr(not(test), allow(dead_code))]
    pub words: Vec<&'static str>,
    signs: Vec<Sign>,
    pub offer: Offer,
}

const TABLE: &str = include_str!("../data/infer.txt");

fn quality(name: &str) -> Quality {
    match name {
        "Tired" => Quality::Tired,
        "Hungry" => Quality::Hungry,
        "Lost" => Quality::Lost,
        "Poor" => Quality::Poor,
        "Cold" => Quality::Cold,
        "Wet" => Quality::Wet,
        "Hurt" => Quality::Hurt,
        "Ill" => Quality::Ill,
        "New" => Quality::New,
        other => panic!("infer.txt: no quality {other}"),
    }
}

fn wished(name: &str) -> Concept {
    match name {
        "Eat" => Concept::Eat,
        "Sleep" => Concept::Sleep,
        "Rest" => Concept::Rest,
        other => panic!("infer.txt: no wish {other}"),
    }
}

fn offer_named(name: &str) -> Offer {
    match name {
        "sleep" => Offer::Sleep,
        "eat" => Offer::Eat,
        "way" => Offer::Way,
        "work" => Offer::Work,
        "shelter" => Offer::Shelter,
        "help" => Offer::Help,
        "who" => Offer::Who,
        other => panic!("infer.txt: no offer {other}"),
    }
}

/// The rows of the table, in file order.
pub(crate) fn rows() -> Vec<Row> {
    TABLE
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let mut cols = l.split('|').map(str::trim);
            let words = cols.next().unwrap_or("").split(',').map(str::trim).collect();
            let signs = cols.next().unwrap_or("").split(',').map(str::trim).map(|s| match s.strip_prefix("want-") {
                Some(act) => Sign::Wish(wished(act)),
                None if s == "no-coins" => Sign::NoCoins,
                None => Sign::Quality(quality(s)),
            }).collect();
            Row { words, signs, offer: offer_named(cols.next().unwrap_or("")) }
        })
        .collect()
}

/// The sign a clause of the speaker's gives: a quality said of themself, or having no coins.
fn sign(k: &Content) -> Option<Sign> {
    if k.agent != Arg::Speaker {
        return None;
    }
    if k.pred == Concept::Be && !k.neg {
        return k.quality.map(Sign::Quality);
    }
    // "I have no coins.": a negative of having coins (or a purse of none).
    if k.pred == Concept::Have && (k.neg && matches!(k.thing, Arg::Thing { concept: Concept::Coin, .. }) || k.coins == Some(0) && !k.neg) {
        return Some(Sign::NoCoins);
    }
    // "I want to eat.", "I would like to sleep.": the act wished for is the thing, and what it is done to is not said
    // ("I want to eat bread." is a wish for bread: the seller's matter, not a need of a place).
    if k.pred == Concept::Want && !k.neg && matches!(k.patient, Arg::None | Arg::Unknown) && matches!(k.inner_agent, Arg::None | Arg::Speaker) {
        if let Arg::Thing { concept, det: Det::Bare, .. } = k.thing {
            return Some(Sign::Wish(concept));
        }
    }
    None
}

/// The offer a line of the speaker's leads to: from the line, or from the first of the clauses joined to it that has a sign.
pub(crate) fn offer_for(c: &Content) -> Option<Offer> {
    let table = rows();
    let signs = std::iter::once(c).chain(c.link.iter().flat_map(|l| l.others.iter())).filter_map(sign);
    signs.into_iter().find_map(|s| table.iter().find(|r| r.signs.contains(&s)).map(|r| r.offer))
}

/// The clauses a line states: its event, or each of those joined by "and".
fn stated(m: &Message) -> Vec<&Node> {
    match m.nodes.first() {
        Some(Node::Op { op: Op::And, args }) => args.iter().filter_map(|id| m.nodes.get(usize::from(id.0))).collect(),
        first => first.into_iter().collect(),
    }
}

/// What a stated clause says the speaker now is, needs or wishes to do: the event and the concept beside it.
fn of_the_speaker(m: &Message, clause: &Node) -> Option<(&'static str, &'static str)> {
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    let named = |n: Option<&Node>| match n {
        Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) => Some(legend::name_of(*concept)),
        _ => None,
    };
    match clause {
        Node::Ev { concept, roles, attrs } if !attrs.negative && !matches!(attrs.tense, Some((Tense::Past | Tense::Future, _))) => {
            let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(id));
            let mine = [Role::Agent, Role::Theme].into_iter().any(|r| at(r) == Some(&Node::En(Ent::Speaker)));
            let beside = named(at(Role::Quality)).or_else(|| named(at(Role::Theme)))?;
            mine.then(|| (legend::name_of(*concept), beside))
        }
        // "I want to sleep."
        Node::Op { op: Op::Wants, args } if node(args.first()?) == Some(&Node::En(Ent::Speaker)) => match node(args.get(1)?)? {
            Node::Ev { concept, roles, attrs } if !attrs.negative && roles.len() == 1 => Some(("Want", legend::name_of(*concept))),
            _ => None,
        },
        _ => None,
    }
}

/// Whether a line says, alone or beside another clause, that the speaker needs rest ("I'm tired and I need to rest.").
pub(crate) fn needs_rest(m: &Message) -> bool {
    stated(m).into_iter().filter_map(|n| of_the_speaker(m, n)).any(|said| matches!(said, ("Need", "Rest" | "Sleep")))
}

/// The offer the message of a line leads to: from the first of its clauses that says a state or a wish of the table.
pub(crate) fn offer_in(m: &Message) -> Option<Offer> {
    let table = rows();
    stated(m).into_iter().filter_map(|n| of_the_speaker(m, n)).find_map(|(event, beside)| {
        let fits = |s: &Sign| match s {
            Sign::Quality(q) => matches!(event, "Be" | "Feel") && format!("{q:?}") == beside,
            Sign::Wish(c) => matches!(event, "Need" | "Want") && legend::name_of(c.mcl()) == beside,
            Sign::NoCoins => false,
        };
        table.iter().find(|r| r.signs.iter().any(fits)).map(|r| r.offer)
    })
}

fn the(concept: Concept) -> Arg {
    Arg::Thing { concept, det: Det::The, referent: None }
}

/// "Where is the X?"
fn where_is(concept: Concept) -> Content {
    let mut k = Content::new(Concept::Be);
    k.agent = the(concept);
    k.place = Arg::Asked;
    k
}

fn place_of(ask: &answers::place::Ask, k: &Content) -> Option<SpeechPlan> {
    answers::place::reply(ask, Act::AskWh(Wh::Where), k).filter(|p| p.certainty != Certainty::DontKnow)
}

/// "That sounds hard.": what is said when there is nothing to offer.
fn sympathise(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(lingua::say::Np::Dummy).quality(Quality::Hard).register(reg).plan()
}

/// A newcomer is welcomed to the town by its name, once: when that is what the resident said last, the line is taken in with
/// an acknowledgement. None for one who does not live in the town.
fn welcomed(me: PersonId, g: &Ground, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    let world = g.sim.world();
    world.people.get(me.index())?;
    let welcome = lingua::say::welcome(&world.name, reg);
    if tr.again.is_some_and(|said| said.utt.content == welcome.utt.content) {
        return Some(Say::new(Act::Exclaim, Concept::See).agent(lingua::say::Np::Speaker).thing(lingua::say::Np::Dummy).register(reg).plan());
    }
    Some(welcome)
}

/// Who is who: a resident the speaker knows of, best known first, by name and trade as `answers/people.rs` tells them; else what the resident does.
fn who_is_who(me: PersonId, asker: PersonId, g: &Ground, reg: Register) -> Option<SpeechPlan> {
    const TRADES: [&str; 7] = ["baker", "smith", "farmer", "carpenter", "warden", "stallkeeper", "cook"];
    let world = g.sim.world();
    let mut known: Vec<(u8, PersonId, String)> = world
        .people
        .iter()
        .filter(|p| p.id != me && p.id != asker && TRADES.contains(&p.trade.as_str()) && g.soc.minds.relation(me, p.id).familiarity > 0)
        .map(|p| (g.soc.minds.relation(me, p.id).familiarity, p.id, p.name.clone()))
        .collect();
    known.sort_by_key(|(f, id, _)| (std::cmp::Reverse(*f), *id));
    let a = answers::people::Ask { me, asker, now: g.sim.now(), reg, g };
    for (_, _, name) in known {
        let mut k = Content::new(Concept::Be);
        k.agent = Arg::Name(name);
        k.thing = Arg::Asked;
        if let Some(p) = answers::people::reply(&a, Act::AskWh(Wh::Who), &k).filter(|p| p.certainty != Certainty::DontKnow) {
            return Some(p);
        }
    }
    let a = answers::own::Ask { me, asker, now: g.sim.now(), reg, g };
    let mut k = Content::new(Concept::Do);
    k.agent = Arg::Addressee;
    k.thing = Arg::Asked;
    answers::own::reply(&a, Act::AskWh(Wh::What), &k)
}

/// Lodging asked of one who works at the inn: it answers for its own house. None for anyone else.
pub(crate) fn lodging(me: PersonId, g: &Ground, reg: Register) -> Option<SpeechPlan> {
    let world = g.sim.world();
    let p = world.people.get(me.index())?;
    (world.place(p.work).kind == world::PlaceKind::Tavern)
        .then(|| Say::new(Act::Offer, Concept::Sleep).agent(lingua::say::Np::Addressee).place(lingua::say::Np::This(Concept::Inn)).register(reg).plan())
}

/// What the resident says to a state the speaker names: the offer of the row, else sympathy. None when the line says no state of the table.
pub(crate) fn meet(me: PersonId, asker: PersonId, c: &Content, g: &Ground, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    let offer = offer_for(c).or_else(|| c.frame.as_ref().and_then(|f| f.message.as_deref()).and_then(offer_in))?;
    // "I'd like some bread, but I have no money.": what is wished for is the matter, and work is not asked for.
    if matches!(offer, Offer::Work) && std::iter::once(c).chain(c.link.iter().flat_map(|l| l.others.iter())).any(|k| matches!(k.pred, Concept::Want | Concept::Buy) && !k.neg) {
        return None;
    }
    let ask = answers::place::Ask { me, asker, now: g.sim.now(), reg, g };
    let world = g.sim.world();
    let works_at = |kind: world::PlaceKind| world.people.get(me.index()).is_some_and(|p| world.place(p.work).kind == kind);
    let said = match offer {
        // One is never sent to oneself: the inn answers for its own house, and a hurt told to the shrine gets sympathy.
        Offer::Sleep if works_at(world::PlaceKind::Tavern) => lodging(me, g, reg),
        Offer::Eat if works_at(world::PlaceKind::Tavern) => {
            Some(Say::new(Act::Offer, Concept::Eat).agent(lingua::say::Np::Addressee).place(lingua::say::Np::This(Concept::Inn)).register(reg).plan())
        }
        // nobody of the town can heal: a hurt is met with sympathy and sends nowhere
        Offer::Help => Some(crate::reply::reaction::acknowledge(Quality::Bad, reg)),
        Offer::Sleep => {
            let mut k = Content::new(Concept::Sleep);
            k.agent = Arg::Speaker;
            k.place = Arg::Asked;
            place_of(&ask, &k)
        }
        Offer::Eat => {
            let mut k = Content::new(Concept::Eat);
            k.agent = Arg::Speaker;
            k.place = Arg::Asked;
            place_of(&ask, &k)
        }
        Offer::Way => {
            let mut k = Content::new(Concept::Be);
            k.agent = Arg::Speaker;
            k.place = Arg::Asked;
            place_of(&ask, &k).or_else(|| place_of(&ask, &where_is(Concept::Square)))
        }
        Offer::Work => crate::reply::work_step(me, asker, g, tr, reg),
        // "I'm cold.": the inn as the place to get warm, when the resident knows it.
        Offer::Shelter => answers::place::known_inn(&ask).map(|inn| {
            Say::new(Act::Assert, Concept::Be).agent(lingua::say::Np::Name(inn)).quality(Quality::Warm).register(reg).plan()
        }),
        Offer::Who => welcomed(me, g, reg, tr).or_else(|| who_is_who(me, asker, g, reg)),
    };
    Some(said.unwrap_or_else(|| sympathise(reg)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use lingua::speech_plan::LanguageContext;
    use crate::test_tongue::tongue;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, PlaceKind, Pos, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
        visitor: PersonId,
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
        Town { sim, soc, projects: Projects::new(), stands, visitor }
    }

    impl Town {
        fn ground(&self) -> Ground<'_> {
            Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] }
        }

        fn name(&self, kind: PlaceKind) -> String {
            self.sim.world().places.iter().find(|p| p.kind == kind).expect("a place of the kind").name.clone()
        }

        /// What `me` says to the line with the switch `infer`: the first plan, realised.
        fn said(&self, me: PersonId, line: &str, infer: bool) -> String {
            let g = self.ground();
            let analysis = tongue().analyze(line, &LanguageContext::everything());
            let tr = Trade { organic: true, infer, ..Trade::OLD };
            let mut ctx = know::context::Context::new(1);
            ctx.owner = Some(self.visitor);
            let turn = crate::reply::respond(me, &analysis, &mut ctx, &g, self.sim.now(), 0, &tr).expect("an answer");
            tongue().realize(&turn.parts[0].said.plan, &LanguageContext::everything()).text
        }
    }

    fn content(line: &str) -> Content {
        let a = tongue().analyze(line, &LanguageContext::everything());
        a.readings.first().and_then(|r| r.utt.content.clone()).unwrap_or_else(|| panic!("no reading of {line:?}"))
    }

    #[test]
    fn the_table_is_whole() {
        let t = rows();
        for r in &t {
            assert!(!r.words.is_empty() && !r.signs.is_empty());
        }
        let offers: Vec<Offer> = t.iter().map(|r| r.offer).collect();
        assert_eq!(offers, [Offer::Sleep, Offer::Eat, Offer::Way, Offer::Work, Offer::Shelter, Offer::Help, Offer::Who]);
    }

    /// Lines the reader reads, and the offer each leads to.
    const READ: &[(&str, Offer)] = &[
        ("Today I'm exhausted.", Offer::Sleep),
        ("I am so tired.", Offer::Sleep),
        ("I am hungry.", Offer::Eat),
        ("I'm starving.", Offer::Eat),
        ("I am lost.", Offer::Way),
        ("I have no coins.", Offer::Work),
        ("I am cold.", Offer::Shelter),
        ("I'm wet.", Offer::Shelter),
        ("I am hurt.", Offer::Help),
        ("I am ill.", Offer::Help),
        ("I am new.", Offer::Who),
        ("I feel worn out.", Offer::Sleep),
        ("I am broke.", Offer::Work),
        ("I am new here.", Offer::Who),
        ("I could eat a horse.", Offer::Eat),
        ("I want to eat.", Offer::Eat),
        ("I would like to eat.", Offer::Eat),
        ("I want to sleep.", Offer::Sleep),
        ("I want to rest.", Offer::Sleep),
    ];

    #[test]
    fn each_state_leads_to_its_offer_and_a_look_alike_to_none() {
        for (line, offer) in READ {
            assert_eq!(offer_for(&content(line)), Some(*offer), "{line}");
        }
        for line in ["The bread is cold.", "My friend is tired.", "The inn is old.", "I am not tired.", "I want to eat bread.", "I want bread.", "I do not want to eat."] {
            assert_eq!(offer_for(&content(line)), None, "{line}");
        }
    }

    #[test]
    fn a_resident_who_knows_offers_and_one_who_does_not_sympathises() {
        let t = town();
        let me = PersonId(0);
        let inn = t.name(PlaceKind::Tavern);
        // the one asked keeps the inn: it answers for its own house
        assert_eq!(t.said(me, "Today I'm exhausted.", true), "You can sleep at the inn.");
        assert_eq!(t.said(me, "I am hungry.", true), "You can eat at the inn.");
        assert_eq!(t.said(me, "I am cold.", true), format!("{inn} is warm."));
        assert_eq!(t.said(me, "I am hurt.", true), "I am sorry to hear that.");
        assert!(t.said(me, "I am lost.", true).starts_with("You"));
        let who = t.said(me, "I am new here.", true);
        println!("who: {who}");
        assert_eq!(who, format!("Welcome to {}.", t.sim.world().name));
        let stranger = |line: &str| {
            let g = t.ground();
            let tr = Trade { organic: true, infer: true, ..Trade::OLD };
            let p = meet(t.visitor, PersonId(0), &content(line), &g, Register::Plain, &tr).expect("an offer or sympathy");
            tongue().realize(&p, &LanguageContext::everything()).text
        };
        let none = stranger("Today I am exhausted.");
        println!("sympathy: {none}");
        for (line, _) in READ.iter().filter(|(_, o)| matches!(o, Offer::Sleep | Offer::Eat | Offer::Shelter)) {
            assert_eq!(stranger(line), none, "{line}");
        }
        assert_eq!(stranger("I am hurt."), "I am sorry to hear that.");
        assert!(!none.contains(&inn));
    }

    #[test]
    fn with_the_switch_off_the_line_is_only_acknowledged() {
        let t = town();
        for (line, _) in READ {
            let off = t.said(PersonId(0), line, false);
            assert!(!off.contains(&t.name(PlaceKind::Tavern)) && !off.contains(&t.name(PlaceKind::Shrine)), "{line}: {off}");
        }
        assert_eq!(t.said(PersonId(0), "Today I'm exhausted.", false), "I am sorry to hear that.");
        for line in ["The bread is cold.", "My friend is tired."] {
            assert_eq!(t.said(PersonId(0), line, true), t.said(PersonId(0), line, false), "{line}");
        }
    }

    #[test]
    fn one_is_never_sent_to_itself() {
        let t = town();
        let works = |trade: &str| t.sim.world().people.iter().find(|p| p.trade == trade).map(|p| p.id).expect("one of the trade");
        assert!(!t.said(works("acolyte"), "I am hurt.", true).contains(&t.name(PlaceKind::Shrine)));
        assert!(!t.said(works("host"), "I am tired.", true).contains(&t.name(PlaceKind::Tavern)));
    }
}
