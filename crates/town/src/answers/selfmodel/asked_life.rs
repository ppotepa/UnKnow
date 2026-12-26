//! Questions about the resident's own life that no other file of `selfmodel` takes: where it was, whether it has been
//! somewhere, since when it is here, why it works or dislikes, how often it goes somewhere, what it has in its purse.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Time;
use lingua::mcl::{legend, Act as MAct, Aspect, Certainty, Concept as MConcept, Ent, Message, Modality, Node, NodeId, Role, Source, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use crate::answers::own::{in_part, Ask};
use crate::answers::people::{tells, Tells};
use crate::answers::plans::{longest, part_range};
use crate::answers::Said as _;

pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id): &(Role, NodeId)| m.nodes.get(usize::from(id.0)));
    let me = matches!(at(Role::Agent), Some(Node::En(Ent::Addressee)));
    let asked = |r: Role| matches!(at(r), Some(Node::En(Ent::Asked)));
    let desc = |r: Role| match at(r) { Some(Node::En(Ent::Desc { concept, .. })) => Some(*concept), _ => None };
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    match (m.act, legend::name_of(*concept)) {
        (MAct::AskWh, "Be") if past && !attrs.negative && matches!(at(Role::Theme), Some(Node::En(Ent::Addressee))) && asked(Role::Place) =>
            was(a, desc(Role::Time).map(legend::name_of)),
        // "Have you ever been to the capital?": of being and going only, never of another deed done there
        (MAct::AskIf, "Be" | "Go" | "Come") if past && me && !attrs.negative => been(a, m, desc(Role::Goal).or_else(|| desc(Role::Place))?),
        (MAct::AskWh, "Come") if past && me && !attrs.negative && asked(Role::Time)
            && (matches!(at(Role::Goal), None | Some(Node::En(Ent::Place(_)))) || desc(Role::Goal) == Some(Concept::Town.mcl())) => crate::answers::own::years(a),
        (MAct::AskWh, "Labour") if me && !attrs.negative && asked(Role::Cause) => Some(crate::answers::own::trade(a)),
        // "Have you lived here long?": the years, as "How long ...?" is answered
        (MAct::AskIf, "Live") if me && !attrs.negative && attrs.aspect == Some(Aspect::Done) && at(Role::Place) == Some(&Node::En(Ent::Unknown)) =>
            crate::answers::own::years(a),
        // "Have you lived here long?" read as the duration asked: the years in town
        (MAct::AskWh, "Live") if me && !attrs.negative && asked(Role::Amount) && desc(Role::Time).map(legend::name_of) == Some("Duration")
            && here_or_town(a, at(Role::Place)) => crate::answers::own::years(a),
        // "Have you ever lived at the forge?": only its home is where it lives
        (MAct::AskIf, "Live") if me && !attrs.negative => lives_at(a, at(Role::Place)?),
        // "Why don't you like the host?": of its own tie it knows, whatever it holds
        (MAct::AskWh, "Like") if me && attrs.negative && asked(Role::Cause) =>
            tie_to_trade(a, lingua::concepts::from_mcl(desc(Role::Patient)?)?),
        // "What do you want in life?": what it is short of
        (MAct::AskWh, "Want") if me && !attrs.negative && !past && crate::answers::extra::core(m, roles) == 2 && asked(Role::Theme) => {
            let item = super::wants::needed(a.me, a.g, a.now)?;
            Some(Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(item)).register(a.reg).said())
        }
        // "Nobody was there.": taken in, never a word about itself
        (MAct::Assert, "Be") if past && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Person")
            && attrs.negative => Some(Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).register(a.reg).plan()),
        (MAct::AskWh, "Go") if me && asked(Role::Time) && attrs.aspect == Some(Aspect::Habit) => goes(a, desc(Role::Goal)?),
        (MAct::AskWh, "Have") if me && asked(Role::Amount) && desc(Role::Theme) == Some(Concept::Coin.mcl()) => purse(a),
        (MAct::AskWh, "Be") if !past && !attrs.negative && roles.iter().all(|(r, _)| matches!(r, Role::Theme | Role::Place | Role::Cause)) && matches!(at(Role::Theme), Some(Node::En(Ent::Addressee))) && asked(Role::Cause) =>
            why_here(a, m, at(Role::Place)),
        // "What do you know?", "What can I ask you?": what it can tell is its news
        (MAct::AskWh, "Know") if me && !attrs.negative && asked(Role::Topic) && crate::answers::extra::core(m, roles) == 2 && m.names.is_empty() => Some(tidings(a)),
        (MAct::AskWh, "Ask") if !attrs.negative && !past && crate::answers::extra::core(m, roles) == 3 && asked(Role::Topic) && matches!(at(Role::Agent), Some(Node::En(Ent::Speaker)))
            && matches!(at(Role::Recipient), Some(Node::En(Ent::Addressee))) => Some(tidings(a)),
        (MAct::AskWh, "Be") if !past && !attrs.negative && matches!(at(Role::Theme), Some(Node::En(Ent::Addressee))) && asked(Role::Topic)
            && desc(Role::Quality).map(legend::name_of) == Some("Good") => Some(crate::answers::own::trade(a)),
        (MAct::AskIf, "Make") if me && !past && !attrs.negative && attrs.modality == Modality::Can && desc(Role::Theme).map(legend::name_of) == Some("Meal") => {
            let cooks = a.g.sim.world().people.get(a.me.index()).and_then(|p| crate::concepts::mcl_of_trade(&p.trade))
                .is_some_and(|c| legend::name_of(c) == "Cook");
            let say = Say::new(Act::Assert, Concept::Make).agent(Np::Speaker).thing(Np::A(Concept::Meal))
                .verb_group(None, None, Modality::Can);
            Some(if cooks { say } else { say.no() }.register(a.reg).said())
        }
        _ => None,
    }
}

/// No place said, the town, or the place where the talk is: "here".
fn here_or_town(a: &Ask, place: Option<&Node>) -> bool {
    match place {
        None | Some(Node::En(Ent::Unknown)) => true,
        Some(Node::En(Ent::Place(p))) => a.g.stands.iter().any(|s| s.who == a.me && s.place.is_some_and(|h| h.0 == *p)),
        Some(Node::En(Ent::Desc { concept, .. })) => legend::name_of(*concept) == "Town",
        _ => false,
    }
}

/// A place asked as where it lives that is not its home: the home is told instead.
fn lives_at(a: &Ask, asked: &Node) -> Option<SpeechPlan> {
    // A kind of place that the home is not ("at the forge") is not where it lives.
    if let Node::En(Ent::Desc { concept, .. }) = asked {
        let kinds = crate::concepts::place_kinds_of_mcl(*concept);
        let world = a.g.sim.world();
        let home = world.people.get(a.me.index())?.home;
        if kinds.is_empty() || kinds.contains(&world.places.get(home.index())?.kind) {
            return None;
        }
        let there = Np::The(lingua::concepts::from_mcl(*concept)?);
        return Some(Say::new(Act::Assert, Concept::Live).agent(Np::Speaker).place(there).register(a.reg).no().said());
    }
    let Node::En(Ent::Place(id)) = asked else { return None };
    let world = a.g.sim.world();
    let home = world.people.get(a.me.index())?.home;
    if home.0 == *id {
        return None;
    }
    let name = world.places.get(home.index())?.name.clone();
    Some(Say::new(Act::Assert, Concept::Live).agent(Np::Speaker).place(Np::Name(name)).register(a.reg).said())
}

/// The liking it has for the one of that trade it knows, else that it knows none; a dislike held is for the telling rules.
fn tie_to_trade(a: &Ask, trade: Concept) -> Option<SpeechPlan> {
    let trades = crate::concepts::trades_of_mcl(trade.mcl());
    // of its own trade it says nothing of another
    if a.g.sim.world().people.get(a.me.index()).is_none_or(|p| trades.contains(&p.trade.as_str())) {
        return None;
    }
    let known = a.g.sim.world().people.iter()
        .find(|p| p.id != a.me && trades.contains(&p.trade.as_str()) && a.g.soc.minds.relation(a.me, p.id).familiarity > 0);
    let say = match known {
        Some(p) if a.g.soc.minds.relation(a.me, p.id).liking < 0 => return crate::answers::own::opinion_of_trade(a, trade),
        Some(p) if a.g.soc.minds.relation(a.me, p.id).liking == 0 => return None,
        Some(_) => Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::The(trade)),
        None => Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::The(trade)).negated(true),
    };
    Some(say.register(a.reg).said())
}

/// "Why are you here?": its work, its home, else what the round has it do at this hour; of a place named, what the round has it do there.
fn why_here(a: &Ask, m: &Message, place: Option<&Node>) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let person = world.people.get(a.me.index())?;
    let here = match place {
        Some(Node::En(Ent::Place(p))) => kernel::PlaceId(*p),
        Some(Node::En(Ent::Name(n))) => crate::answers::place::meant(&crate::answers::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g },
            &lingua::say::Arg::Name(m.names.get(usize::from(*n))?.clone()))?,
        _ => a.g.stands.iter().find(|s| s.who == a.me).and_then(|s| s.place)?,
    };
    let own = |pred: Concept| Say::new(Act::Assert, pred).agent(Np::Speaker).place(Np::Name(world.place(here).name.clone()));
    let say = if here == person.work {
        own(Concept::WorkV)
    } else if here == person.home {
        own(Concept::Live)
    } else if person.routine.is_empty() {
        return None;
    } else if matches!(place, Some(Node::En(Ent::Name(_)))) {
        // being there is no reason of its own
        let slot = person.routine.iter().find(|s| s.place == here && matches!(s.activity, world::Activity::Work | world::Activity::Sleep | world::Activity::Meal))?;
        crate::answers::plans::at_slot(slot.activity, world.place(here), true)
    } else {
        let slot = person.slot_at((a.now.hour() * 60 + a.now.minute()) as u16);
        crate::answers::plans::at_slot(slot.activity, world.place(slot.place), true)
    };
    Some(say.register(a.reg).said())
}

/// What it holds to speak of: the town it lives in and its own work, never the news of the hour.
fn tidings(a: &Ask) -> SpeechPlan {
    let world = a.g.sim.world();
    let town = Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::The(Concept::Town));
    let say = match world.people.get(a.me.index()) {
        Some(p) => {
            let work = Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).place(Np::Name(world.place(p.work).name.clone()));
            town.link(lingua::mcl::Op::And, vec![work], None)
        }
        None => town,
    };
    say.register(a.reg).said()
}
/// "Where were you last night?": the place of the round at that part of the day; of yesterday as a whole, the work.
fn was(a: &Ask, part: Option<&str>) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let person = world.people.get(a.me.index())?;
    let (place, when) = match part.and_then(part_range) {
        Some(range) => (longest(person, range).filter(|_| !person.routine.is_empty()).map_or(person.home, |(_, p)| p), None),
        None if part == Some("Yesterday") => (person.work, Some(Time::Yesterday)),
        None => return None,
    };
    let np = if place == person.home { Np::Bare(Concept::Home) } else { Np::Name(world.place(place).name.clone()) };
    let say = Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).place(np).verb_group(Some(Tense::Past), None, Modality::None);
    let say = match when { Some(t) => say.time(t), None => say };
    Some(say.register(a.reg).said())
}

/// "Have you ever been to the capital?": yes when a belief of its own life puts it in an entry of that kind, else no,
/// said as the question was asked. A kind the canon knows nothing of is left to the other answers.
fn been(a: &Ask, m: &Message, kind: MConcept) -> Option<SpeechPlan> {
    let canon = &a.g.sim.world().canon;
    let name = legend::name_of(kind);
    if canon.by_concept(name).is_empty() {
        return None;
    }
    let there = crate::answers::hush::held_of(&a.g.soc.minds, a.me).any(|h| {
        let k = h.claim.message();
        let Some(Node::Ev { roles, .. }) = k.nodes.first() else { return false };
        let node = |id: &NodeId| k.nodes.get(usize::from(id.0));
        roles.iter().any(|(r, id)| *r == Role::Agent && node(id) == Some(&Node::En(Ent::Person(a.me.0))))
            && roles.iter().any(|(r, id)| matches!(r, Role::Goal | Role::Source | Role::Place)
                && matches!(node(id), Some(Node::En(Ent::Canon(c))) if canon.entry(world::canon::CanonId(*c)).is_some_and(|e| e.concept == name)))
    });
    let mut own = m.clone();
    own.act = MAct::Assert;
    own.certainty = Certainty::Sure;
    own.source = Source::None;
    for n in &mut own.nodes {
        if let Node::En(e) = n {
            if *e == Ent::Addressee {
                *e = Ent::Speaker;
            }
        }
    }
    if let Some(Node::Ev { attrs, .. }) = own.nodes.first_mut() {
        attrs.negative = !there;
    }
    let own = own.canonical();
    own.validate().ok()?;
    crate::speech::default_tongue().plan_of(&own, a.reg)
}

/// "How often do you go to the inn?": the part of the day the round has it there most; with none, that it does not.
fn goes(a: &Ask, kind: MConcept) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let person = world.people.get(a.me.index())?;
    let kinds = crate::concepts::place_kinds_of_mcl(kind);
    if kinds.is_empty() || person.routine.is_empty() {
        return None;
    }
    let there = |p: kernel::PlaceId| world.places.get(p.index()).is_some_and(|q| crate::answers::place::is_of_mcl(world, q, kinds, kind));
    let minutes = |name: &str| part_range(name).map_or(0, |r| (r.0..r.1).filter(|&t| there(person.slot_at(t).place)).count());
    let best = ["Morning", "Evening", "Night"].into_iter().map(|w| (minutes(w), w)).filter(|(n, _)| *n > 0).max_by_key(|(n, _)| *n);
    let say = Say::new(Act::Assert, Concept::Go).agent(Np::Speaker).place(Np::The(lingua::concepts::from_mcl(kind)?)).register(a.reg);
    match best {
        Some((_, word)) => in_part(say, word, a.reg),
        None => Some(say.negated(true).said()),
    }
}

/// "How much money do you have?": the coins of its own purse; to one it tells nothing, that it would rather not say.
fn purse(a: &Ask) -> Option<SpeechPlan> {
    if tells(a.g.soc.minds.relation(a.me, a.asker).trust) == Tells::Not {
        return Some(crate::answers::nonanswer::not_told(a.me, a.asker, a.g));
    }
    let coins = a.g.living?.ledger.coins(crate::ledger::Account::Person(a.me));
    let have = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker);
    let say = if coins == 0 { have.thing(Np::Bare(Concept::Coin)).no() } else { have.thing(Np::Bare(Concept::Coin)).qty(coins) };
    Some(say.register(a.reg).said())
}
