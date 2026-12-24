//! The moves about work, goods, lies, invitations and referrals.

use super::*;

pub fn work_about(query: super::super::dialogue::Work, label: Option<String>) -> Analysis {
    use super::super::dialogue::{Hours, Work};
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
            // closing asks when the place is shut, the rest when it is not
            let closing = when == Hours::Closing;
            c.neg = !closing;
            if when != Hours::Now {
                let (act, mact, time) = if matches!(when, Hours::Opening | Hours::Closing) {
                    (Act::AskWh(Wh::When), mcl::Act::AskWh, Node::En(Ent::Asked))
                } else { (Act::AskIf, mcl::Act::AskIf, description("Night")) };
                let mut nodes = vec![
                    event("Be", &[(Role::Theme, 1), (Role::Quality, 2), (Role::Time, 3)],
                        Attrs { negative: !closing, ..Attrs::NONE }),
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

pub(super) fn help_question() -> (Act, Content) {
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

pub(in super::super) fn denial(claim: Option<&Message>) -> Message {
    lie(false, true, None, true, claim)
}

/// Keep the assertion in its original perspective for a denial. In a
/// challenge "I don't have it" becomes "you don't have it".
pub(super) fn lie(why: bool, past: bool, aspect: Option<mcl::Aspect>, deny: bool, claim: Option<&Message>) -> Message {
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
        nodes.extend(super::super::frame::shifted(topic, 3));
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
