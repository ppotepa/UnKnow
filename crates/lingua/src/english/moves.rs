//! Candidate meanings for turns whose interpretation needs the conversation.

use super::{
    adapt, Act, Analysis, Arg, Certainty, Concept, Content, Frame, Reading, Utterance, Wh,
};
use crate::mcl::{self, legend, Attrs, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};
use super::{dialogue::{Alias, Detail, Goods, Kin, Notice, Payment, Personal, Route}, Det, Time, Quality};

fn named(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::Bare, referent: None }
}

/// A recognized question about the addressee, including a confirmed repair.
pub fn detail(detail: Detail) -> Analysis {
    let mut reading = match detail {
        Detail::Name => {
            let mut content = Content::new(Concept::Name);
            content.owner = Arg::Addressee;
            content.thing = Arg::Asked;
            super::read::question_reading((Act::AskWh(Wh::What), content))
        }
        Detail::Age => super::speech::age_query("you", "are").expect("present addressee age"),
        Detail::Profession | Detail::Occupation =>
            super::speech::occupation_query("you").expect("addressee occupation"),
    };
    reading.confidence = 92;
    Analysis::from_reading(reading)
}

pub fn alias(alias: Alias) -> Analysis {
    let mut reading = match alias {
        Alias::Detail(kind) => return detail(kind),
        Alias::PreviousAnswer => return previous_words(),
        Alias::Clock => return Analysis::from_reading(super::read::question_reading(super::read::clock_content())),
        Alias::Calendar => {
            let day = Arg::Thing { concept: Concept::Day, det: Det::The, referent: None };
            return Analysis::from_reading(super::read::question_reading(super::read::calendar_content(day)));
        }
        Alias::Thanks => Reading { utt: Utterance { act: Act::Thank, content: None, cue: None },
            confidence: 92, certainty: Certainty::Sure },
        Alias::Tired => {
            let mut content = Content::new(Concept::Be);
            content.agent = Arg::Addressee;
            content.thing = Arg::Unknown;
            content.quality = Some(Quality::Tired);
            super::read::question_reading((Act::AskIf, content))
        }
        Alias::Help => super::read::question_reading(help_question()),
    };
    reading.confidence = 92;
    Analysis::from_reading(reading)
}

/// Bind the ware in a seller question against the listener's vocabulary.
pub fn local_seller(ware: &[String], completion: &str, context: &super::LanguageContext) -> Analysis {
    use crate::mcl::legend::Class;
    let theme = ware.last()
        .and_then(|head| super::lexicon::lookup(head).noun)
        .filter(|(concept, plural)| {
            matches!(legend::entry(concept.mcl()).class, Class::Thing | Class::Material | Class::Animal | Class::Trade)
                && (ware.len() > 1 || *plural || super::lexicon::entry(*concept).mass)
        })
        .filter(|_| !Concept::ALL.contains(&Concept::Sell) || context.knows.binary_search(&Concept::Sell).is_ok())
        .and_then(|_| super::read::arg_of_text(ware, context));
    if let Some(theme @ Arg::Thing { concept, det, .. }) = theme {
        // The noun reader treats an indefinite coin as a sum, not a thing.
        if concept != Concept::Coin || det != Det::A {
            let mut content = Content::new(Concept::Sell);
            content.agent = Arg::Asked;
            content.thing = theme;
            let mut reading = super::read::question_reading((Act::AskWh(Wh::Who), content));
            reading.confidence = 92;
            return Analysis::from_reading(reading);
        }
    }
    use super::LanguageEngine;
    super::Engine.analyze(completion, context)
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
pub fn story(question: super::dialogue::Story) -> Analysis {
    use super::dialogue::Story;
    let wh = match question {
        Story::Who => Wh::Who,
        Story::Why => Wh::Why,
        Story::When => Wh::When,
        Story::Where => Wh::Where,
        Story::Next | Story::First | Story::Last | Story::Again | Story::Stop | Story::About(_) => Wh::What,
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

fn description(name: &str) -> Node {
    Node::En(Ent::Desc { concept: legend::concept(name).expect("known dialogue concept"),
        count: None, qualities: Vec::new(), given: false, of: None })
}

/// Keep the question on the property, not the resident. In “Are you
/// well?” the property is overt and the question is a confirmation.
pub fn condition(query: super::dialogue::Condition, today: bool) -> Analysis {
    use super::dialogue::Condition;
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

pub fn knowledge(item: Concept) -> Analysis {
    let mut c = Content::new(Concept::Know);
    c.agent = Arg::Addressee;
    c.thing = named(item);
    let nodes = vec![
        event("Know", &[(Role::Agent, 1), (Role::Topic, 2)], Attrs::NONE),
        Node::En(Ent::Addressee),
        event("Be", &[(Role::Theme, 3), (Role::Quality, 4)], Attrs::NONE),
        Node::En(Ent::Desc { concept: item.mcl(), count: None, qualities: Vec::new(), given: false, of: None }),
        Node::En(Ent::Asked),
    ];
    structured(Act::AskWh(Wh::What), c, message(mcl::Act::AskWh, nodes))
}

pub fn daypart(part: Concept) -> Analysis {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.thing = named(part);
    analysis(Act::AskIf, Some(c))
}

pub fn origin() -> Analysis {
    let mut c = Content::new(Concept::Come);
    c.agent = Arg::Addressee;
    c.place = Arg::Thing { concept: Concept::Town, det: Det::This, referent: None };
    let nodes = vec![
        event("Come", &[(Role::Agent, 1), (Role::Source, 2), (Role::Goal, 3)], Attrs::NONE),
        Node::En(Ent::Addressee), description("Town"), Node::En(Ent::Unknown),
    ];
    structured(Act::AskIf, c, message(mcl::Act::AskIf, nodes))
}

pub fn residence(place: Option<u32>) -> Analysis {
    let mut c = Content::new(Concept::Live);
    c.agent = Arg::Addressee;
    c.place = if place.is_some() { Arg::Thing { concept: Concept::Place, det: Det::The, referent: None } } else { Arg::Asked };
    let nodes = vec![
        event("Live", &[(Role::Agent, 1), (Role::Place, 2)], Attrs::NONE),
        Node::En(Ent::Addressee), Node::En(place.map_or(Ent::Asked, Ent::Place)),
    ];
    let (act, mact) = if place.is_some() { (Act::AskIf, mcl::Act::AskIf) }
        else { (Act::AskWh(Wh::Where), mcl::Act::AskWh) };
    structured(act, c, message(mact, nodes))
}

pub fn who_has_trade(trade: Concept) -> Analysis {
    let mut c = Content::new(Concept::Be);
    c.agent = named(trade);
    c.thing = Arg::Asked;
    analysis(Act::AskWh(Wh::Who), Some(c))
}

pub fn acquaintance(name: String, when: Time) -> Analysis {
    let mut c = Content::new(Concept::Meet);
    c.agent = Arg::Addressee;
    c.patient = Arg::Name(name.clone());
    c.time = when.clone();
    let mut roles = vec![(Role::Agent, 1), (Role::Patient, 2)];
    let mut nodes = vec![Node::En(Ent::Unknown), Node::En(Ent::Addressee), Node::En(Ent::Name(0))];
    if matches!(when, Time::Yesterday | Time::Today) {
        roles.push((Role::Time, 3));
        nodes.push(description(if when == Time::Today { "Today" } else { "Yesterday" }));
    }
    nodes[0] = event("Meet", &roles, Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE });
    let mut m = message(mcl::Act::AskIf, nodes);
    m.names.push(name);
    structured(Act::AskIf, c, m)
}

/// "How well do you know Yora?": whether the listener knows the person; the degree is left to the answer.
pub fn closeness(name: String) -> Analysis {
    let mut c = Content::new(Concept::Know);
    c.agent = Arg::Addressee;
    c.patient = Arg::Name(name);
    analysis(Act::AskIf, Some(c))
}

/// "Are you waiting for someone?": no concept says waiting, so the meaning kept is that of staying.
pub fn waiting(name: Option<String>) -> Analysis {
    let mut c = Content::new(Concept::Stay);
    c.agent = Arg::Addressee;
    if let Some(name) = name { c.patient = Arg::Name(name); }
    analysis(Act::AskIf, Some(c))
}

/// A question about a claim just talked of. Which claim it is belongs to the talk.
pub fn held(question: &super::dialogue::Held) -> Analysis {
    use super::dialogue::Held;
    let mut c = Content::new(Concept::Know);
    let act = match question {
        Held::HowKnow => { c.agent = Arg::Addressee; Act::AskWh(Wh::Why) }
        Held::WhoSays => { c = Content::new(Concept::Say); c.agent = Arg::Asked; Act::AskWh(Wh::Who) }
        Held::SameSay { name } => { c = Content::new(Concept::Say); c.agent = Arg::Name(name.clone()); Act::AskIf }
        Held::WhoElse => { c.agent = Arg::Asked; Act::AskWh(Wh::Who) }
    };
    analysis(act, Some(c))
}

/// "What did you quarrel about?": the event; what it was over has no place in a message.
pub fn dispute(fight: bool, listener: bool, name: Option<String>) -> Analysis {
    let mut c = Content::new(if fight { Concept::Attack } else { Concept::Quarrel });
    c.agent = match name {
        Some(name) => Arg::Name(name),
        None if listener => Arg::Addressee,
        None => Arg::Unknown,
    };
    c.frame = Some(Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: None });
    analysis(Act::AskWh(Wh::Why), Some(c))
}

/// "I was wrong about that.": what is kept is that the speaker did not know. Which claim falls is not in the words:
/// it is the last one the speaker gave the listener.
pub fn withdrawal() -> Analysis {
    let mut c = Content::new(Concept::Know);
    c.agent = Arg::Speaker;
    c.neg = true;
    c.frame = Some(Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: None });
    analysis(Act::Assert, Some(c))
}

/// "Why did you walk away?"
pub fn why_left() -> Analysis {
    let mut c = Content::new(Concept::Leave);
    c.agent = Arg::Addressee;
    c.frame = Some(Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: None });
    analysis(Act::AskWh(Wh::Why), Some(c))
}

/// "How can I get bread?": whether the one who wants the goods can have them. The way is left to the answer.
pub fn way(mine: bool, goods: Concept) -> Analysis {
    let mut c = Content::new(Concept::Have);
    c.agent = if mine { Arg::Speaker } else { Arg::Addressee };
    c.thing = named(goods);
    c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::Can, act: None, message: None });
    analysis(Act::AskIf, Some(c))
}

pub fn work(query: super::dialogue::Work) -> Analysis {
    work_about(query, None)
}

pub fn work_about(query: super::dialogue::Work, label: Option<String>) -> Analysis {
    use super::dialogue::{Hours, Work};
    let site = |concept| Arg::Thing { concept, det: Det::The, referent: None };
    let mut c = Content::new(Concept::WorkV);
    c.agent = Arg::Addressee;
    let act = match query {
        Work::At(place) => { c.place = site(place); Act::AskIf }
        Work::ManagerHere { addressed: true } => {
            c.place = site(Concept::Place);
            Act::AskIf
        }
        Work::Others | Work::Manager(_) | Work::ManagerHere { .. } | Work::Supervisor => {
            c.agent = Arg::Asked;
            c.place = label.map(Arg::Name).unwrap_or_else(|| site(query.site().unwrap_or(Concept::Place)));
            Act::AskWh(Wh::Who)
        }
        Work::Own(place) | Work::Owner(place) => {
            c.pred = Concept::Own;
            c.thing = label.map(Arg::Name).unwrap_or(Arg::Thing { concept: place, det: Det::This, referent: None });
            if matches!(query, Work::Owner(_)) {
                c.agent = Arg::Asked;
                Act::AskWh(Wh::Who)
            } else { Act::AskIf }
        }
        Work::Hours { place, when } => {
            c.pred = Concept::Be;
            c.agent = label.clone().map(Arg::Name).unwrap_or_else(|| site(place.unwrap_or(Concept::Place)));
            c.quality = Some(Quality::Shut);
            c.neg = true;
            if when != Hours::Now {
                let (act, mact, time) = if when == Hours::Opening {
                    (Act::AskWh(Wh::When), mcl::Act::AskWh, Node::En(Ent::Asked))
                } else { (Act::AskIf, mcl::Act::AskIf, description("Night")) };
                let mut nodes = vec![
                    event("Be", &[(Role::Theme, 1), (Role::Quality, 2), (Role::Time, 3)],
                        Attrs { negative: true, ..Attrs::NONE }),
                    Node::En(Ent::Desc { concept: place.unwrap_or(Concept::Place).mcl(),
                        count: None, qualities: Vec::new(), given: true, of: None }),
                    description("Shut"), time,
                ];
                if label.is_some() { nodes[1] = Node::En(Ent::Name(0)); }
                let mut m = message(mact, nodes);
                m.names.extend(label);
                return structured(act, c, m);
            }
            c.time = Time::Now;
            Act::AskIf
        }
        Work::Open(place) => {
            c.pred = Concept::Open;
            c.thing = site(place.unwrap_or(Concept::Place));
            Act::Request
        }
        Work::Crop => {
            c.pred = Concept::Make;
            c.thing = Arg::Asked;
            Act::AskWh(Wh::What)
        }
    };
    analysis(act, Some(c))
}

fn help_question() -> (Act, Content) {
    let mut content = Content::new(Concept::Need);
    content.agent = Arg::Asked;
    content.thing = named(Concept::Help);
    (Act::AskWh(Wh::Who), content)
}

pub fn notice(topic: Notice) -> Analysis {
    match topic {
        Notice::NeedWork | Notice::HiringHere => {
            let seeking = topic == Notice::NeedWork;
            let mut c = Content::new(if seeking { Concept::Need } else { Concept::Have });
            c.agent = if seeking { Arg::Speaker } else { Arg::Addressee };
            c.thing = named(Concept::Job);
            analysis(if seeking { Act::Assert } else { Act::AskIf }, Some(c))
        }
        Notice::Jobs | Notice::Hiring => {
            let mut c = Content::new(Concept::Know);
            c.agent = Arg::Addressee;
            c.thing = named(Concept::Job);
            c.time = Time::Now;
            let nodes = vec![
                event("Know", &[(Role::Agent, 1), (Role::Topic, 2)], Attrs::NONE),
                Node::En(Ent::Addressee), description("Job"),
            ];
            structured(Act::AskIf, c, message(mcl::Act::AskIf, nodes))
        }
        Notice::OtherHelp => {
            let (act, content) = help_question();
            analysis(act, Some(content))
        }
        Notice::News | Notice::More | Notice::Today => {
            let mut c = Content::new(Concept::Happen);
            c.thing = Arg::Asked;
            if topic == Notice::Today { c.time = Time::Today; }
            analysis(Act::AskWh(Wh::What), Some(c))
        }
    }
}

pub fn personal(topic: Personal) -> Analysis {
    match topic {
        Personal::Newcomer => {
            let mut c = Content::new(Concept::Be);
            c.agent = Arg::Speaker;
            c.thing = named(Concept::Newcomer);
            analysis(Act::Assert, Some(c))
        }
        Personal::Glad => analysis(Act::Exclaim, None),
        Personal::Help | Personal::Need(_) | Personal::Purpose => {
            let mut c = Content::new(Concept::Need);
            c.agent = Arg::Addressee;
            c.thing = match topic {
                Personal::Help => named(Concept::Help),
                Personal::Need(Some(concept)) => named(concept),
                Personal::Purpose => Arg::Third(2),
                _ => Arg::Asked,
            };
            let act = if topic == Personal::Need(None) || topic == Personal::Purpose {
                Act::AskWh(Wh::What)
            } else { Act::AskIf };
            analysis(act, Some(c))
        }
    }
}

/// Bind the slots of an exchange without guessing who owns the goods.
/// A stack id is supplied only for taking a particular open offer.
pub fn goods(action: Goods, item: Concept, count: Option<u32>, stack: Option<u32>) -> Analysis {
    let (act, pred, agent) = match action {
        Goods::Price => (Act::AskWh(Wh::HowMuch), Concept::Cost, Arg::None),
        Goods::CheckQuantity => (Act::AskIf, Concept::Cost, Arg::None),
        Goods::Stock => (Act::AskWh(Wh::HowMany), Concept::Have, Arg::Addressee),
        Goods::Available => (Act::AskIf, Concept::Have, Arg::Addressee),
        Goods::Request => (Act::Request, Concept::Buy, Arg::Speaker),
        Goods::Want => (Act::Assert, Concept::Want, Arg::Speaker),
        Goods::ForSale => (Act::AskIf, Concept::Sell, Arg::Addressee),
        Goods::Take { .. } => (Act::Promise, Concept::Take, Arg::Speaker),
        Goods::Borrow { .. } | Goods::ShortLoan => (Act::Request, Concept::Borrow, Arg::Speaker),
        Goods::ReviseSum => (Act::Request, Concept::Lend, Arg::Addressee),
        Goods::Bid | Goods::BidOwned => (Act::AskIf, Concept::Buy, Arg::Addressee),
        Goods::OfferSale => (Act::Offer, Concept::Sell, Arg::Speaker),
        Goods::BidAmount => (Act::AskWh(Wh::HowMuch), Concept::Give, Arg::Addressee),
    };
    let mut c = Content::new(pred);
    c.agent = agent;
    if action == Goods::ReviseSum {
        c.coins = count;
        c.patient = Arg::Speaker;
    } else {
        c.thing = Arg::Thing { concept: item, det: Det::The, referent: stack };
        c.qty = count;
        match action {
            Goods::BidAmount | Goods::Bid => c.patient = Arg::Speaker,
            Goods::BidOwned => {
                // the same reading as "buy my grain": the owner is said, as the reader of "my" says it
                c.patient = Arg::Speaker;
                c.owner = Arg::Speaker;
                c.thing = Arg::Thing { concept: item, det: Det::My, referent: stack };
            }
            Goods::OfferSale => c.patient = Arg::Addressee,
            Goods::Borrow { yours } => {
                c.patient = Arg::Addressee;
                if yours { c.owner = Arg::Addressee; }
            }
            Goods::ShortLoan => {
                c.patient = Arg::Addressee;
                c.time = Time::Until(Box::new(Time::Tomorrow));
            }
            _ => {}
        }
    }
    analysis(act, Some(c))
}

pub fn check_lot(item: Concept, qty: u32, coins: u32) -> Analysis {
    let mut c = Content::new(Concept::Cost);
    c.thing = Arg::Thing { concept: item, det: Det::The, referent: None };
    c.qty = Some(qty);
    c.coins = Some(coins);
    analysis(Act::AskIf, Some(c))
}

pub fn lot_bid(item: Concept, qty: u32, coins: u32) -> Analysis {
    let mut c = Content::new(Concept::Buy);
    c.agent = Arg::Addressee;
    c.patient = Arg::Speaker;
    c.thing = named(item);
    c.qty = Some(qty);
    c.coins = Some(coins);
    analysis(Act::AskIf, Some(c))
}

pub fn can_deliver(what: Option<(Concept, u32)>, coins: Option<u32>) -> Analysis {
    let mut c = Content::new(if what.is_some() { Concept::Bring } else { Concept::Pay });
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    if let Some((item, qty)) = what { c.thing = named(item); c.qty = Some(qty); }
    c.coins = coins;
    c.time = Time::Tomorrow;
    c.frame = Some(Frame { modality: Modality::Can, tense: None, aspect: None, act: None, message: None });
    analysis(Act::Assert, Some(c))
}

pub fn decline(item: Concept, today: bool) -> Analysis {
    let mut c = Content::new(Concept::Buy);
    c.agent = Arg::Speaker;
    c.thing = named(item);
    c.neg = true;
    if today { c.time = Time::Today; }
    analysis(Act::Refuse, Some(c))
}

pub fn payment(action: Payment) -> Analysis {
    if action == Payment::Withdraw {
        return analysis(Act::Refuse, None);
    }
    let mut c = Content::new(Concept::Pay);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c.neg = action == Payment::CannotPay;
    c.time = if c.neg { Time::Today } else if action == Payment::Later { Time::Later } else { Time::Tomorrow };
    let act = match action {
        Payment::Repay => Act::Promise,
        Payment::Credit | Payment::Later => Act::AskIf,
        Payment::CannotPay => Act::Assert,
        Payment::Withdraw => unreachable!(),
    };
    analysis(act, Some(c))
}

/// A challenge concerning a claim the other person may have made.
pub fn challenge(why: bool, past: bool, aspect: Option<mcl::Aspect>) -> Analysis {
    challenge_about(why, past, aspect, None)
}

pub fn challenge_about(why: bool, past: bool, aspect: Option<mcl::Aspect>, claim: Option<&Message>) -> Analysis {
    let mut content = Content::new(Concept::Say);
    content.agent = Arg::Addressee;
    content.patient = Arg::Speaker;
    let act = if why { Act::AskWh(Wh::Why) } else { Act::AskIf };
    structured(act, content, lie(why, past, aspect, false, claim))
}

pub(super) fn denial(claim: Option<&Message>) -> Message {
    lie(false, true, None, true, claim)
}

/// Keep the assertion in its original perspective for a denial. In a
/// challenge "I don't have it" becomes "you don't have it".
fn lie(why: bool, past: bool, aspect: Option<mcl::Aspect>, deny: bool, claim: Option<&Message>) -> Message {
    let tense = Some((if past { Tense::Past } else { Tense::Now }, None));
    let event = event(
        "Lie",
        &[(Role::Agent, 1), (Role::Recipient, 2), (Role::Topic, 3)],
        Attrs {
            negative: deny,
            tense,
            aspect,
            ..Attrs::NONE
        },
    );
    let (agent, recipient) = if deny { (Ent::Speaker, Ent::Addressee) } else { (Ent::Addressee, Ent::Speaker) };
    let mut nodes = vec![event, Node::En(agent), Node::En(recipient)];
    let mut names = Vec::new();
    if let Some(topic) = claim.filter(|m| m.act == mcl::Act::Assert && m.nodes.len() + 6 <= mcl::MAX_NODES
        && matches!(m.nodes.first(), Some(Node::Ev { .. } | Node::Op { .. })) && m.validate().is_ok()) {
        names.clone_from(&topic.names);
        nodes.extend(super::frame::shifted(topic, 3));
        if !deny {
            for n in &mut nodes[3..] {
                match n {
                    Node::En(Ent::Speaker) => *n = Node::En(Ent::Addressee),
                    Node::En(Ent::Addressee) => *n = Node::En(Ent::Speaker),
                    _ => {}
                }
            }
        }
    } else {
        nodes.push(Node::Nx { start: 0, len: 0 });
    }
    let mut m = if why { reason(nodes) }
        else { message(if deny { mcl::Act::Assert } else { mcl::Act::AskIf }, nodes) };
    m.names = names;
    if claim.is_some() && m.validate().is_err() { return lie(why, past, aspect, deny, None); }
    m
}

/// Asks whether the other person wants to negotiate a trade.
pub fn invitation() -> Analysis {
    let nodes = vec![
        event(
            "Want",
            &[(Role::Agent, 1), (Role::Topic, 2)],
            Attrs::NONE,
        ),
        Node::En(Ent::Addressee),
        event(
            "Sell",
            // Either partner can offer goods. No seller, goods or sum yet.
            &[(Role::Agent, 4), (Role::Theme, 3)],
            Attrs::NONE,
        ),
        Node::En(Ent::Unknown),
        Node::En(Ent::Unknown),
    ];
    let mut content = Content::new(Concept::Want);
    content.agent = Arg::Addressee;
    structured(Act::AskIf, content, message(mcl::Act::AskIf, nodes))
}

/// Asks for the reason to consult someone of the recommended trade.
pub fn referral(trade: Concept) -> Analysis {
    let Some(concept) = adapt::to_legend(trade)
        .filter(|c| legend::get(*c).is_some_and(|entry| entry.class == legend::Class::Trade))
    else {
        return fragment();
    };
    let nodes = vec![
        event(
            "Ask",
            &[(Role::Agent, 1), (Role::Recipient, 2), (Role::Topic, 3)],
            Attrs {
                modality: Modality::Should,
                ..Attrs::NONE
            },
        ),
        Node::En(Ent::Speaker),
        Node::En(Ent::Desc {
            concept,
            count: None,
            qualities: Vec::new(),
            of: None,
            given: true,
        }),
        Node::En(Ent::Unknown),
    ];
    let mut content = Content::new(Concept::Ask);
    content.agent = Arg::Speaker;
    content.patient = Arg::Thing {
        concept: trade,
        det: super::Det::The,
        referent: None,
    };
    structured(Act::AskWh(Wh::Why), content, reason(nodes))
}

/// The borrower is asking why the addressee declined to lend, not refusing a loan.
pub fn why_loan(item: Concept) -> Analysis {
    let nodes = vec![
        event("Lend", &[(Role::Agent, 1), (Role::Theme, 2), (Role::Recipient, 3)],
            Attrs { negative: true, ..Attrs::NONE }),
        Node::En(Ent::Addressee),
        Node::En(Ent::Desc { concept: item.mcl(), count: None, qualities: Vec::new(), given: true, of: None }),
        Node::En(Ent::Speaker),
    ];
    let mut c = Content::new(Concept::Lend);
    c.agent = Arg::Addressee;
    c.patient = Arg::Speaker;
    c.thing = named(item);
    c.neg = true;
    structured(Act::AskWh(Wh::Why), c, reason(nodes))
}

pub fn why_stock(item: Option<Concept>) -> Analysis {
    let (pred, theme) = match item {
        Some(goods) => (Concept::Have, goods),
        None => (Concept::Sell, Concept::Thing),
    };
    let nodes = vec![
        event(legend::name_of(pred.mcl()), &[(Role::Agent, 1), (Role::Theme, 2)], Attrs { negative: true, ..Attrs::NONE }),
        Node::En(Ent::Addressee),
        Node::En(Ent::Desc { concept: theme.mcl(), count: None, qualities: Vec::new(), given: true, of: None }),
    ];
    let mut c = Content::new(pred);
    c.agent = Arg::Addressee;
    c.thing = named(theme);
    c.neg = true;
    structured(Act::AskWh(Wh::Why), c, reason(nodes))
}

/// An unfinished conversational move supplies no proposition.
/// A question again with its two people put right: "You, not me." wants the listener as the one who acts.
/// None when neither of the two stands in that place, so that nobody else is ever put there.
pub fn roles_repaired(question: &Message, agent_is_listener: bool) -> Option<Analysis> {
    let actor = match question.nodes.first()? {
        Node::Op { op, args } if op.has_holder() => *args.first()?,
        Node::Ev { roles, .. } => roles.iter().find(|(role, _)| *role == Role::Agent)?.1,
        _ => return None,
    };
    let listens = match question.nodes.get(usize::from(actor.0))? {
        Node::En(Ent::Addressee) => true,
        Node::En(Ent::Speaker) => false,
        _ => return None,
    };
    let mut m = question.clone();
    if listens != agent_is_listener {
        for node in &mut m.nodes {
            if let Node::En(who) = node {
                *who = match *who {
                    Ent::Speaker => Ent::Addressee,
                    Ent::Addressee => Ent::Speaker,
                    _ => continue,
                };
            }
        }
        m = m.canonical();
    }
    m.validate().ok()?;
    let plan = super::speech::plan_of_message(&m, super::Register::Plain)?;
    Some(Analysis::from_reading(Reading { utt: plan.utt, confidence: 80, certainty: plan.certainty }))
}

pub fn fragment() -> Analysis {
    analysis(Act::Clarify, None)
}

/// A location question whose topic is the addressee's place of work.
pub fn work_location() -> Analysis {
    let mut content = Content::new(Concept::WorkV);
    content.agent = Arg::Addressee;
    content.place = Arg::Asked;
    Analysis::from_reading(super::read::question_reading((Act::AskWh(Wh::Where), content)))
}

/// Keep all the roles and attributes of the previous question. Check that
/// the substituted noun really filled its topic, never a time or participant.
pub fn follow_question(m: Message, expected: Concept, item: Concept) -> Option<Analysis> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if m.act != mcl::Act::AskIf || *concept != expected.mcl() || m.validate().is_err() {
        return None;
    }
    let role = |r| m.nodes.get(roles.iter().find(|p| p.0 == r)?.1.0 as usize);
    let mut c = Content::new(expected);
    let slot = match expected {
        Concept::Ask if matches!(attrs.tense, Some((Tense::Past, _)))
            && role(Role::Agent) == Some(&Node::En(Ent::Speaker)) && role(Role::Recipient) == Some(&Node::En(Ent::Addressee)) => {
            c.agent = Arg::Speaker;
            c.patient = Arg::Addressee;
            Role::Topic
        }
        Concept::Have if *attrs == Attrs::NONE && roles.len() == 2 && role(Role::Agent) == Some(&Node::En(Ent::Addressee)) => {
            c.agent = Arg::Addressee;
            Role::Theme
        }
        _ => return None,
    };
    if !matches!(role(slot), Some(Node::En(Ent::Desc { concept, .. })) if *concept == item.mcl()) {
        return None;
    }
    c.thing = Arg::Thing { concept: item, det: super::Det::Bare, referent: None };
    Some(structured(Act::AskIf, c, m))
}

/// The cause of the question's main event is the single open answer.
fn reason(mut nodes: Vec<Node>) -> Message {
    let open = nodes.len() as u8;
    let cause = open + 1;
    let effect = open + 2;
    nodes.push(Node::En(Ent::Asked));
    nodes.push(event("Happen", &[(Role::Topic, open)], Attrs::NONE));
    let root = Node::Op {
        op: Op::Because,
        args: vec![NodeId(effect), NodeId(cause)],
    };
    let main = std::mem::replace(&mut nodes[0], root);
    nodes.push(main);
    message(mcl::Act::AskWh, nodes)
}

fn event(name: &str, roles: &[(Role, u8)], attrs: Attrs) -> Node {
    Node::Ev {
        concept: legend::concept(name).expect("known dialogue event"),
        roles: roles.iter().map(|&(role, id)| (role, NodeId(id))).collect(),
        attrs,
    }
}

fn message(act: mcl::Act, nodes: Vec<Node>) -> Message {
    Message {
        act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: mcl::Source::None,
        nodes,
        names: Vec::new(),
    }
}

fn structured(act: Act, mut content: Content, message: Message) -> Analysis {
    debug_assert!(message.validate().is_ok(), "invalid conversational graph: {}", message.spell());
    content.frame = Some(Frame {
        tense: None,
        aspect: None,
        modality: Modality::None,
        act: None,
        message: Some(Box::new(message.canonical())),
    });
    analysis(act, Some(content))
}

fn analysis(act: Act, content: Option<Content>) -> Analysis {
    let reading = Reading {
        utt: Utterance {
            act,
            content,
            cue: None,
        },
        confidence: 80,
        certainty: Certainty::Sure,
    };
    Analysis {
        readings: vec![reading.clone()],
        unknown: Vec::new(),
        class_only: Vec::new(),
        missing: Vec::new(),
        unsupported: None,
        ambiguous_ref: false,
        sentences: vec![reading],
        alternatives: Vec::new(),
        seq: Default::default(),
        marks: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_day_account_asks_for_past_actions_by_the_addressee() {
        use super::super::dialogue::{construction, Form};
        use super::{adapt, day_account, Act, Arg, Concept, Time, Wh};

        for (text, yesterday, day, time) in [
            ("What did you do today?", false, "Today", Time::Today),
            ("What did you do yesterday?", true, "Yesterday", Time::Yesterday),
            ("Yesterday, what did you do?", true, "Yesterday", Time::Yesterday),
        ] {
            assert_eq!(construction(text), Some(Form::DayAccount { yesterday }), "{text}");
            let analysis = day_account(yesterday);
            let reading = &analysis.readings[0];
            assert_eq!(reading.utt.act, Act::AskWh(Wh::What));
            let content = reading.utt.content.as_ref().unwrap();
            assert_eq!(content.pred, Concept::Do);
            assert_eq!(content.agent, Arg::Addressee);
            assert_eq!(content.thing, Arg::Asked);
            assert_eq!(content.time, time);
            let (meaning, _) = adapt::reading_to_mcl(reading);
            assert!(meaning.validate().is_ok());
            assert_eq!(meaning.spell(), format!(
                "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D {day}"
            ));
        }
        for text in [
            "What do you do today?",
            "What did I do yesterday?",
            "What did you do tomorrow?",
            "What did you buy yesterday?",
            "What did you do yesterday, and who was there?",
        ] {
            assert!(!matches!(construction(text), Some(Form::DayAccount { .. })), "{text}");
        }
    }

    #[test]
    fn seller_ware_role_preserves_noun_reading_and_recovery() {
        use super::super::{dialogue::{construction, Form}, Engine, LanguageContext, LanguageEngine};
        use super::{local_seller, Concept};

        for ware in ["bread", "wood", "a hammer", "an apple", "the apples", "apples", "apple", "loaves", "a coin", "coins", "farmer"] {
            let input = format!("Who sells {ware} around here?");
            let Some(Form::LocalSeller { ware, completion }) = construction(&input) else {
                panic!("expected a seller construction for {input}");
            };
            let mut context = LanguageContext::everything();
            for knows_bread in [true, false] {
                if !knows_bread { context.knows.retain(|concept| *concept != Concept::Bread); }
                let expected = Engine.analyze(&completion, &context);
                let actual = local_seller(&ware, &completion, &context);
                assert_eq!(actual.readings, expected.readings, "{input}");
                let meaning = |analysis: &super::Analysis| analysis.readings.iter()
                    .map(|reading| super::adapt::reading_to_mcl(reading).0.spell())
                    .collect::<Vec<_>>();
                assert_eq!(meaning(&actual), meaning(&expected), "{input}");
                assert_eq!(actual.unknown, expected.unknown, "{input}");
                assert_eq!(actual.class_only, expected.class_only, "{input}");
                assert_eq!(actual.missing, expected.missing, "{input}");
            }
        }
    }
    #[test]
    fn fixed_aliases_match_the_previous_question_readings() {
        use super::super::{Engine, LanguageContext, LanguageEngine};
        use super::{alias, Alias};

        for kind in [Alias::PreviousAnswer, Alias::Thanks, Alias::Tired, Alias::Help, Alias::Clock, Alias::Calendar] {
            let expected = Engine.analyze(kind.surface(), &LanguageContext::everything());
            let actual = alias(kind);
            assert_eq!(actual.readings, expected.readings, "{kind:?}");
            assert_eq!(actual.sentences, expected.sentences, "{kind:?}");
            assert_eq!(actual.missing, expected.missing, "{kind:?}");
        }
    }
    #[test]
    fn typed_detail_matches_the_previous_question_readings() {
        use super::super::{Engine, LanguageContext, LanguageEngine};
        use super::{detail, Detail};

        for kind in [Detail::Name, Detail::Age, Detail::Profession, Detail::Occupation] {
            let expected = Engine.analyze(kind.question(), &LanguageContext::everything());
            let actual = detail(kind);
            assert_eq!(actual.readings, expected.readings, "{kind:?}");
            assert_eq!(actual.sentences, expected.sentences, "{kind:?}");
            assert_eq!(actual.missing, expected.missing, "{kind:?}");
        }
    }
    use super::*;

    fn heard(a: &Analysis, act: Act) -> Message {
        assert_eq!(a.readings.len(), 1);
        assert_eq!(a.sentences, a.readings);
        assert_eq!(a.readings[0].utt.act, act);
        let (message, lost) = super::super::speech::heard(&a.readings[0]);
        message.validate().unwrap();
        assert!(lost.0.is_empty(), "{lost:?}");
        assert!(message.names.is_empty());
        assert!(!message.nodes.iter().any(|node| matches!(
            node,
            Node::En(Ent::Person(_) | Ent::Place(_) | Ent::Thing(_))
        )));
        message
    }

    #[test]
    fn challenge_asks_about_a_possible_lie_and_leaves_the_claim_open() {
        for why in [false, true] {
            for past in [false, true] {
                let act = if why { Act::AskWh(Wh::Why) } else { Act::AskIf };
                let message = heard(&challenge(why, past, None), act);
                let text = message.spell();
                assert!(
                    text.contains("Ev Lie agent:")
                        && text.contains("En addressee")
                        && text.contains("En speaker")
                );
                assert!(text.contains("Nx 0+0"));
                assert_eq!(text.contains("t:past"), past);
                assert_eq!(text.contains("t:now"), !past);
                assert_eq!(text.contains("En asked"), why);
            }
        }
    }

    #[test]
    fn invitation_is_a_question_of_interest_without_a_good_or_a_price() {
        let message = heard(&invitation(), Act::AskIf);
        assert_eq!(message.act, mcl::Act::AskIf);
        let text = message.spell();
        let seller = message.nodes.iter().find_map(|n| match n {
            Node::Ev { concept, roles, .. } if legend::name_of(*concept) == "Sell" =>
                roles.iter().find(|r| r.0 == Role::Agent).map(|r| &message.nodes[r.1.0 as usize]),
            _ => None,
        });
        assert_eq!(seller, Some(&Node::En(Ent::Unknown)));
        assert!(
            text.contains("Ev Want") && text.contains("Ev Sell") && text.contains("En unknown")
        );
        assert!(!message
            .nodes
            .iter()
            .any(|node| matches!(node, Node::Nu { .. } | Node::En(Ent::Desc { .. }))));
    }

    #[test]
    fn referral_asks_why_instead_of_putting_a_person_or_story_in_the_reply() {
        let message = heard(&referral(Concept::Clerk), Act::AskWh(Wh::Why));
        let text = message.spell();
        for part in ["Ev Ask", "m:should", "En D Clerk", "En asked", "En unknown"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        let unfinished = heard(&fragment(), Act::Clarify);
        assert_eq!(unfinished.act, mcl::Act::Clarify);
        assert_eq!(unfinished.nodes, vec![Node::En(Ent::Unknown)]);
        assert_eq!(heard(&referral(Concept::Bread), Act::Clarify), unfinished);
    }
}
