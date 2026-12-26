//! The lookups of a move: aliases, sellers, days, routes, kin and conditions.

use super::*;

pub fn alias(alias: Alias) -> Analysis {
    let mut reading = match alias {
        Alias::Detail(kind) => return detail(kind),
        Alias::PreviousAnswer => return previous_words(),
        Alias::Clock => return Analysis::from_reading(super::super::read::question_reading(super::super::read::clock_content())),
        Alias::Calendar => {
            let day = Arg::Thing { concept: Concept::Day, det: Det::The, referent: None };
            return Analysis::from_reading(super::super::read::question_reading(super::super::read::calendar_content(day)));
        }
        Alias::Thanks => Reading { utt: Utterance { act: Act::Thank, content: None, cue: None },
            confidence: 92, certainty: Certainty::Sure },
        Alias::Tired => {
            let mut content = Content::new(Concept::Be);
            content.agent = Arg::Addressee;
            content.thing = Arg::Unknown;
            content.quality = Some(Quality::Tired);
            super::super::read::question_reading((Act::AskIf, content))
        }
        Alias::Help => super::super::read::question_reading(help_question()),
    };
    reading.confidence = 92;
    Analysis::from_reading(reading)
}

/// Bind the ware in a seller question against the listener's vocabulary.
pub fn local_seller(ware: &[String], completion: &str, context: &super::super::LanguageContext) -> Analysis {
    use crate::mcl::legend::Class;
    let theme = ware.last()
        .and_then(|head| super::super::lexicon::lookup(head).noun)
        .filter(|(concept, plural)| {
            matches!(legend::entry(concept.mcl()).class, Class::Thing | Class::Material | Class::Animal | Class::Trade)
                && (ware.len() > 1 || *plural || super::super::lexicon::entry(*concept).mass)
        })
        .filter(|_| !Concept::ALL.contains(&Concept::Sell) || context.knows.binary_search(&Concept::Sell).is_ok())
        .and_then(|_| super::super::read::arg_of_text(ware, context));
    if let Some(theme @ Arg::Thing { concept, det, .. }) = theme {
        // The noun reader treats an indefinite coin as a sum, not a thing.
        if concept != Concept::Coin || det != Det::A {
            let mut content = Content::new(Concept::Sell);
            content.agent = Arg::Asked;
            content.thing = theme;
            let mut reading = super::super::read::question_reading((Act::AskWh(Wh::Who), content));
            reading.confidence = 92;
            return Analysis::from_reading(reading);
        }
    }
    use super::super::LanguageEngine;
    super::super::Engine.analyze(completion, context)
}

pub fn courtesy(act: Act) -> Analysis {
    debug_assert!(matches!(act, Act::Greet | Act::Farewell | Act::Thank));
    analysis(act, None)
}

/// Check the specialist reading before admitting it as a memory question.
pub fn matches_past(message: &Message, event: Concept, item: Option<Concept>) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = message.nodes.first() else { return false };
    if *concept != event.mcl() || !matches!(attrs.tense, Some((Tense::Past, _)))
        || !matches!(message.act, mcl::Act::AskIf | mcl::Act::AskWh) { return false; }
    let role = |r| message.nodes.get(roles.iter().find(|p| p.0 == r)?.1.0 as usize);
    let partner = if event == Concept::Meet { Role::Patient } else { Role::Recipient };
    let (agent, other) = if event == Concept::Lend { (Ent::Addressee, Ent::Speaker) } else { (Ent::Speaker, Ent::Addressee) };
    if role(Role::Agent) != Some(&Node::En(agent)) || role(partner) != Some(&Node::En(other)) {
        return false;
    }
    match (event, item) {
        (Concept::Ask, None) => role(Role::Topic) == Some(&Node::En(Ent::Asked)),
        (Concept::Pay | Concept::Meet, None) => true,
        (Concept::Ask | Concept::Give | Concept::Lend, Some(item)) => {
            let r = if event == Concept::Ask { Role::Topic } else { Role::Theme };
            matches!(role(r), Some(Node::En(Ent::Desc { concept, .. })) if *concept == item.mcl())
        }
        _ => false,
    }
}

/// The deictic object of "repeat that" is the previous speech event.
pub fn repeat() -> Analysis {
    let mut c = Content::new(Concept::Tell);
    c.agent = Arg::Addressee;
    c.patient = Arg::Speaker;
    c.thing = Arg::Third(2);
    let topic = Ent::Desc { concept: Concept::Thing.mcl(), count: None, qualities: Vec::new(), given: true, of: None };
    let nodes = vec![
        event("Tell", &[(Role::Agent, 1), (Role::Recipient, 2), (Role::Topic, 3)], Attrs::NONE),
        Node::En(Ent::Addressee), Node::En(Ent::Speaker), Node::En(topic),
    ];
    structured(Act::Request, c, message(mcl::Act::Request, nodes))
}

pub fn previous_words() -> Analysis {
    let mut c = Content::new(Concept::Say);
    c.agent = Arg::Addressee;
    c.thing = Arg::Asked;
    let nodes = vec![
        event("Say", &[(Role::Agent, 1), (Role::Topic, 2)], Attrs {
            tense: Some((Tense::Past, None)), ..Attrs::NONE
        }),
        Node::En(Ent::Addressee), Node::En(Ent::Asked),
    ];
    structured(Act::AskWh(Wh::What), c, message(mcl::Act::AskWh, nodes))
}

/// A question about one thing of a story. The story itself is the talk's.
pub fn story(question: super::super::dialogue::Story) -> Analysis {
    use super::super::dialogue::Story;
    let wh = match question {
        Story::Who => Wh::Who,
        Story::Why => Wh::Why,
        Story::When => Wh::When,
        Story::Where => Wh::Where,
        Story::Next | Story::Another | Story::First | Story::Last | Story::Again | Story::Stop | Story::About(_) => Wh::What,
    };
    let mut c = Content::new(Concept::Happen);
    c.thing = Arg::Thing { concept: Concept::Thing, det: Det::The, referent: None };
    c.frame = Some(Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: None });
    analysis(Act::AskWh(wh), Some(c))
}

/// Ask what the addressee did within the named day. Today still uses past tense.
pub fn day_account(yesterday: bool) -> Analysis {
    let mut content = Content::new(Concept::Do);
    content.agent = Arg::Addressee;
    content.thing = Arg::Asked;
    let (time, name) = if yesterday { (Time::Yesterday, "Yesterday") } else { (Time::Today, "Today") };
    content.time = time;
    let day = Ent::Desc {
        concept: legend::concept(name).expect("known relative day"),
        count: None,
        qualities: Vec::new(),
        of: None,
        given: false,
    };
    let nodes = vec![
        event("Do", &[(Role::Agent, 1), (Role::Theme, 2), (Role::Time, 3)], Attrs {
            tense: Some((Tense::Past, None)), ..Attrs::NONE
        }),
        Node::En(Ent::Addressee),
        Node::En(Ent::Asked),
        Node::En(day),
    ];
    structured(Act::AskWh(Wh::What), content, message(mcl::Act::AskWh, nodes))
}

pub fn meal(place: Option<Concept>) -> Analysis {
    let mut c = Content::new(Concept::Eat);
    c.agent = Arg::Speaker;
    c.thing = named(Concept::Food);
    c.place = place.map_or(Arg::Asked, |concept| Arg::Thing { concept, det: super::Det::The, referent: None });
    analysis(if place.is_some() { Act::AskIf } else { Act::AskWh(Wh::Where) }, Some(c))
}

pub fn sleep_tonight() -> Analysis {
    let mut c = Content::new(Concept::Sleep);
    c.agent = Arg::Speaker;
    c.place = Arg::Asked;
    c.time = Time::Tonight;
    analysis(Act::AskWh(Wh::Where), Some(c))
}

pub fn wares() -> Analysis {
    let mut c = Content::new(Concept::Sell);
    c.agent = Arg::Addressee;
    c.thing = Arg::Asked;
    analysis(Act::AskWh(Wh::What), Some(c))
}

pub fn counter(coins: u32) -> Analysis {
    let mut c = Content::new(Concept::Pay);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c.coins = Some(coins);
    analysis(Act::Propose, Some(c))
}

pub fn high_price(item: Concept) -> Analysis {
    let mut c = Content::new(Concept::Buy);
    c.agent = Arg::Speaker;
    c.thing = named(item);
    analysis(Act::Refuse, Some(c))
}

pub fn route(query: Route, destination: Concept) -> Analysis {
    let mut c = Content::new(Concept::Be);
    let place = Arg::Thing { concept: destination, det: Det::The, referent: None };
    c.agent = place.clone();
    let act = match query {
        Route::Location | Route::Bearing | Route::Continue => {
            c.place = Arg::Asked;
            Act::AskWh(Wh::Where)
        }
        Route::Near | Route::FromHome => {
            c.quality = Some(Quality::Near);
            if query == Route::FromHome {
                c.place = Arg::Thing { concept: Concept::Home, det: Det::Your, referent: None };
            }
            Act::AskIf
        }
        Route::Distance | Route::Duration => {
            c.agent = named(Concept::Distance);
            c.place = place;
            c.thing = Arg::Asked;
            Act::AskWh(Wh::What)
        }
    };
    analysis(act, Some(c))
}

pub fn kin(query: Kin, subject: Concept) -> Analysis {
    match query {
        Kin::Spouse | Kin::Children => {
            let mut c = Content::new(Concept::Have);
            c.agent = Arg::Addressee;
            c.thing = named(if query == Kin::Spouse { Concept::Spouse } else { Concept::Child });
            analysis(Act::AskIf, Some(c))
        }
        Kin::Partner => {
            let mut c = Content::new(Concept::Be);
            c.agent = Arg::Thing { concept: Concept::Spouse, det: Det::Your, referent: None };
            c.thing = Arg::Asked;
            analysis(Act::AskWh(Wh::Who), Some(c))
        }
        Kin::FamilyNear => {
            let mut c = Content::new(Concept::Be);
            c.agent = Arg::Thing { concept: subject, det: Det::Your, referent: None };
            c.quality = Some(Quality::Near);
            analysis(Act::AskIf, Some(c))
        }
        Kin::Residence => {
            let mut c = Content::new(Concept::Live);
            c.agent = Arg::Thing { concept: subject, det: Det::Your, referent: None };
            c.place = Arg::Thing { concept: Concept::Town, det: Det::This, referent: None };
            analysis(Act::AskIf, Some(c))
        }
        Kin::Housemates => {
            let mut c = Content::new(Concept::Live);
            c.agent = Arg::Asked;
            c.place = Arg::Thing { concept: Concept::Home, det: Det::Your, referent: None };
            analysis(Act::AskWh(Wh::Who), Some(c))
        }
    }
}

pub(super) fn description(name: &str) -> Node {
    Node::En(Ent::Desc { concept: legend::concept(name).expect("known dialogue concept"),
        count: None, qualities: Vec::new(), given: false, of: None })
}

/// Keep the question on the property, not the resident. In “Are you
/// well?” the property is overt and the question is a confirmation.
pub fn condition(query: super::super::dialogue::Condition, today: bool) -> Analysis {
    use super::super::dialogue::Condition;
    let check = matches!(query, Condition::Well | Condition::Better);
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Addressee;
    if today { c.time = Time::Today; }
    if check { c.quality = Some(Quality::Well); }
    let quality = match query {
        Condition::Better => description("Better"),
        Condition::Well => description("Good"),
        _ => Node::En(Ent::Asked),
    };
    let mut roles = vec![(Role::Theme, 1), (Role::Quality, 2)];
    if today { roles.push((Role::Time, 3)); }
    let mut nodes = vec![event("Be", &roles, Attrs::NONE), Node::En(Ent::Addressee), quality];
    if today { nodes.push(description("Today")); }
    let (act, mact) = if check { (Act::AskIf, mcl::Act::AskIf) } else { (Act::AskWh(Wh::What), mcl::Act::AskWh) };
    structured(act, c, message(mact, nodes))
}
