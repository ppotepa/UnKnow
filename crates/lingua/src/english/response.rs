//! Project a conversational reply into the same plan the hearer and
//! the speaker remember. Wording has access to the full local structure.

use super::{Act, Certainty, Concept as C, Det, Frame, Quality, Register, SpeechPlan, Time};
use super::dialogue::Hours;
use super::lead::{Range, Response};
use super::say::{Np, Say};
use crate::mcl::{self, Aspect, Attrs, Ent, Modality, Node, NodeId, Op, Role, Tense};

fn assertion(pred: C) -> Say {
    Say::new(Act::Assert, pred)
}

fn mine(noun: C) -> Np {
    Np::Det(noun, Det::My, None)
}

fn together<T>(names: &[T], clause: impl Fn(&T) -> Say) -> Option<Say> {
    let (first, rest) = names.split_first()?;
    let head = clause(first);
    // MCL has four name slots and conjunctions of at most four clauses.
    // A longer enumeration stays available on the response itself.
    if rest.is_empty() || names.len() > mcl::MAX_NAMES { return Some(head); }
    Some(head.link(Op::And, rest.iter().map(clause).collect(), None))
}

fn with_message(mut plan: SpeechPlan, m: mcl::Message) -> SpeechPlan {
    let m = m.canonical();
    debug_assert!(m.validate().is_ok(), "{m:?}");
    if let Some(c) = &mut plan.utt.content {
        c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None,
            act: None, message: Some(Box::new(m)) });
    }
    plan
}

/// Report a proposition the speaker delivered to this same listener.
/// Keep every inner role, including world ids, and make Say the outer
/// predicate so a quotation of a price cannot itself become a quote.
pub(super) fn report(answer: &mcl::Message) -> Option<SpeechPlan> {
    if answer.nodes.len() + 2 > mcl::MAX_NODES || answer.validate().is_err()
        || !matches!(answer.nodes.first(), Some(Node::Ev { .. } | Node::Op { .. })) { return None; }
    let outer = mcl::Message { act: mcl::Act::Report, source: mcl::Source::Told(Ent::Speaker), ..answer.clone() };
    let m = super::frame::over(Op::Says, Some(Node::En(Ent::Speaker)), &[answer], &outer)?;
    let s = assertion(C::Say).agent(Np::Speaker).time(Time::Earlier);
    Some(with_message(s.plan(), m))
}

fn time_description(concept: mcl::Concept, count: Option<u16>) -> Node {
    Node::En(Ent::Desc { concept, count, qualities: Vec::new(), given: false, of: None })
}

fn clock_hour(hour: u8) -> Node {
    time_description(mcl::legend::concept("ClockHour").expect("clock hour in legend"), Some(u16::from(hour)))
}

fn add_time(message: &mut mcl::Message, role: Role, value: Node) {
    let time = NodeId(message.nodes.len() as u8);
    message.nodes.push(value);
    if let Node::Ev { roles, .. } = &mut message.nodes[0] {
        roles.push((role, time));
    }
}

fn schedule_transition(header: &mcl::Message, id: u32, hour: u8, closes: bool) -> mcl::Message {
    let name = if closes { "BusinessClose" } else { "BusinessOpen" };
    mcl::Message {
        nodes: vec![
            Node::Ev {
                concept: mcl::legend::concept(name).expect("business transition in legend"),
                roles: vec![(Role::Theme, NodeId(1)), (Role::Time, NodeId(2))],
                attrs: Attrs { aspect: Some(Aspect::Habit), ..Attrs::NONE },
            },
            Node::En(Ent::Place(id)),
            clock_hour(hour),
        ],
        names: Vec::new(),
        ..header.clone()
    }
}

fn schedule_refusal(header: &mcl::Message, id: u32) -> mcl::Message {
    mcl::Message {
        nodes: vec![
            Node::Ev {
                concept: C::Open.mcl(),
                roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))],
                attrs: Attrs { tense: Some((Tense::Now, None)), modality: Modality::Can,
                    negative: true, ..Attrs::NONE },
            },
            Node::En(Ent::Speaker),
            Node::En(Ent::Place(id)),
        ],
        names: Vec::new(),
        ..header.clone()
    }
}

impl Response {
    /// A response that only varies the wording of an existing plan keeps
    /// that plan. This method is for replies chosen directly by the town.
    pub fn plan(&self, reg: Register) -> SpeechPlan {
        let i = |event| assertion(event).agent(Np::Speaker);
        let work = |site: &str| i(C::WorkV).place(Np::Name(site.into()));
        let say = match self {
            Self::Deny { about, .. } => {
                let plan = i(C::Say).patient(Np::Addressee).time(Time::Earlier).no().register(reg).plan();
                return with_message(plan, super::moves::denial(about.as_deref()));
            }
            Self::Route { destination, id, range, .. } => {
                // A bearing is relative to an origin. MCL names the actual
                // landmark, even when its visible name is just "the well".
                let mut s = assertion(C::Be).agent(Np::The(*destination)).place(Np::The(*destination));
                s = match range {
                    Range::Here | Range::Near => s.quality(Quality::Near),
                    Range::Walk => s,
                    Range::Far => s.quality(Quality::Far),
                };
                let mut m = s.message();
                if let Some(Node::Ev { roles, .. }) = m.nodes.first() {
                    if let Some(&(_, place)) = roles.iter().find(|r| r.0 == Role::Place) {
                        m.nodes[place.0 as usize] = Node::En(Ent::Place(*id));
                    }
                }
                return with_message(s.register(reg).plan(), m);
            }
            Self::Schedule { site, id, opens, closes, when, open, request, .. } => {
                let subject = Np::Site(site.clone(), *id);
                let mut state = assertion(C::Be).agent(subject).quality(Quality::Shut).negated(*open);
                if *when == Hours::Now {
                    state = state.time(Time::Now);
                }
                let mut message = state.message();
                if *when == Hours::Night {
                    add_time(&mut message, Role::Time, time_description(C::Night.mcl(), None));
                }
                let message = match (*when, *open, *request) {
                    (Hours::Opening, _, _) => schedule_transition(&message, *id, *opens, false),
                    (Hours::Closing, _, _) => schedule_transition(&message, *id, *closes, true),
                    (Hours::Night, true, _) => {
                        add_time(&mut message, Role::Until, clock_hour(*closes));
                        message
                    }
                    (Hours::Night, false, _) => {
                        let close = schedule_transition(&message, *id, *closes, true);
                        super::frame::conjoin(vec![message, close]).expect("night state and closing hour")
                    }
                    (Hours::Now, false, true) => {
                        let refusal = schedule_refusal(&message, *id);
                        let opening = schedule_transition(&message, *id, *opens, false);
                        super::frame::conjoin(vec![refusal, opening]).expect("refusal and opening hour")
                    }
                    (Hours::Now, _, _) => message,
                };
                return with_message(state.register(reg).plan(), message);
            }
            Self::WorkHere { site, .. } | Self::Workplace { site, .. } => work(site),
            Self::CannotOpen(site) => Say::new(Act::Refuse, C::Open).agent(Np::Speaker).thing(Np::The(*site)),
            Self::Residence { home, .. } => {
                let s = i(C::Live).place(mine(C::Home));
                let mut m = s.message();
                if let Some(Node::Ev { roles, .. }) = m.nodes.first() {
                    if let Some(&(_, place)) = roles.iter().find(|r| r.0 == Role::Place) {
                        m.nodes[place.0 as usize] = Node::En(Ent::Place(*home));
                    }
                }
                return with_message(s.register(reg).plan(), m);
            }
            Self::KeepShop(site) => work(site).thing(Np::The(C::Keeper)),
            Self::OtherWorker(Some(name)) => assertion(C::WorkV).agent(Np::Name(name.clone())).ongoing(),
            Self::Crop { farmer: true } => i(C::WorkV).thing(Np::Bare(C::Grain)),
            Self::Crop { farmer: false } => i(C::Be).thing(Np::A(C::Farmer)).no(),
            Self::Spouse(name) => assertion(C::Be).agent(mine(C::Spouse)).thing(Np::Name(name.clone())),
            Self::Housemates(names) => together(names, |name|
                assertion(C::Live).agent(Np::Name(name.clone())).place(mine(C::Home)))
                .unwrap_or_else(|| i(C::Live).place(mine(C::Home))),
            Self::Regulars(names) => together(names, |name| assertion(C::Come).agent(Np::Name(name.clone()))).unwrap_or_else(|| assertion(C::Come).agent(Np::They).no()),
            Self::YourChoice | Self::Consider => {
                let (who, tense) = if matches!(self, Self::Consider) { (Ent::Speaker, mcl::Tense::Future) } else { (Ent::Addressee, mcl::Tense::Now) };
                let m = mcl::Message {
                    nodes: vec![
                        Node::Ev { concept: mcl::legend::concept("Decide").expect("deciding in legend"), roles: vec![(Role::Agent, NodeId(1))], attrs: Attrs { tense: Some((tense, None)), ..Attrs::NONE } },
                        Node::En(who),
                    ],
                    names: Vec::new(),
                    ..Say::bare(Act::Assert).message()
                };
                return with_message(i(C::Know).register(reg).plan(), m);
            }
            Self::Fellows(names) => together(names, |name| assertion(C::WorkV).agent(Np::Name(name.clone()))).unwrap_or_else(|| i(C::WorkV)),
            Self::Relatives { subject, homes } if !homes.is_empty() => {
                let s = together(homes, |_| assertion(C::Live).agent(mine(*subject)).place(Np::The(C::Home)))
                    .expect("at least one relative");
                let mut m = s.message();
                let places: Vec<_> = m.nodes.iter().filter_map(|node| match node {
                    Node::Ev { roles, .. } => roles.iter().find(|r| r.0 == Role::Place).map(|r| r.1),
                    _ => None,
                }).collect();
                for (place, (_, id)) in places.into_iter().zip(homes) {
                    m.nodes[place.0 as usize] = Node::En(Ent::Place(*id));
                }
                return with_message(s.register(reg).plan(), m);
            }
            Self::FamilyNear(range) => assertion(C::Be).agent(mine(C::Family))
                .quality(if *range == Range::Far { Quality::Far } else { Quality::Near }),
            Self::NoHelpNeeded => i(C::Need).thing(Np::Bare(C::Help)).no(),
            Self::NotBuying => i(C::Buy).thing(Np::Bare(C::Thing)).no().time(Time::Now),
            Self::AskGoods => Say::new(Act::AskWh(super::Wh::What), C::Sell).agent(Np::Addressee).thing(Np::Asked),
            Self::GoodsAt { site, id, mine } =>
                i(C::Sell).thing(Np::Bare(C::Thing)).place(Np::Site(site.clone(), *id)).negated(!*mine),
            Self::NoNeeds => i(C::Need).thing(Np::Bare(C::Thing)).no().time(Time::Now),
            Self::NoWares { .. } | Self::NoStock => i(C::Sell).thing(Np::Bare(C::Thing)).no().time(Time::Now),
            Self::ToolUse(item) => i(C::Use).thing(Np::The(*item)),
            Self::NoJobs | Self::NoHiring => i(C::Know).thing(Np::Bare(C::Job)).no().time(Time::Now),
            Self::NoJobHere => i(C::Have).thing(Np::A(C::Job)).no().time(Time::Now),
            Self::NoNewsToday => i(C::Hear).thing(Np::Bare(C::News)).no().time(Time::Today),
            Self::NoOtherHelp | Self::NoMoreNews => {
                let subject = if matches!(self, Self::NoOtherHelp) { C::Trouble } else { C::News };
                let s = i(C::Hear).thing(Np::Bare(subject)).no();
                let mut m = s.message();
                for node in &mut m.nodes {
                    if let Node::En(Ent::Desc { concept, qualities, .. }) = node {
                        if *concept == subject.mcl() { qualities.extend(Quality::New.mcl()); }
                    }
                }
                return with_message(s.register(reg).plan(), m);
            }
            Self::NothingOwed { mine } => {
                let (by, to) = if *mine { (Ent::Speaker, Ent::Addressee) } else { (Ent::Addressee, Ent::Speaker) };
                let owe = mcl::Message {
                    nodes: vec![
                        Node::Ev {
                            concept: mcl::legend::concept("Owe").expect("owing in legend"),
                            roles: vec![(Role::Agent, NodeId(1)), (Role::Recipient, NodeId(2)), (Role::Theme, NodeId(3))],
                            attrs: Attrs { tense: Some((Tense::Now, None)), negative: true, ..Attrs::NONE },
                        },
                        Node::En(by),
                        Node::En(to),
                        time_description(C::Thing.mcl(), None),
                    ],
                    names: Vec::new(),
                    ..Say::bare(Act::Assert).message()
                };
                let (giver, taker) = if *mine { (Np::Speaker, Np::Addressee) } else { (Np::Addressee, Np::Speaker) };
                let carrier = assertion(C::Give).agent(giver).patient(taker).thing(Np::Bare(C::Thing)).no();
                return with_message(carrier.register(reg).plan(), owe);
            }
            Self::Trusts { name, yes } => i(C::Have).thing(Np::Bare(C::Trust)).owner(Np::Name(name.clone())).negated(!*yes),
            Self::TrustsYou { yes } => i(C::Have).thing(Np::Bare(C::Trust)).owner(Np::Addressee).negated(!*yes),
            Self::WasThere => i(C::See).thing(Np::Bare(C::Thing)).time(Time::Earlier),
            Self::KnownToAll => assertion(C::Know).agent(Np::They).thing(Np::Third(2)),
            Self::KnowsThem => i(C::Know).thing(Np::They),
            Self::AwaitsAnswer => i(C::Ask).patient(Np::Addressee).time(Time::Earlier),
            Self::AwaitsPromise => assertion(C::Promise).agent(Np::Addressee).patient(Np::Speaker).time(Time::Earlier),
            Self::NothingMade => i(C::Make).thing(Np::Bare(C::Thing)).no().time(Time::Today),
            Self::NothingHeld => i(C::Have).thing(Np::Bare(C::Thing)).no().time(Time::Now),
            Self::NothingMore => i(C::Remember).thing(Np::Bare(C::Thing)).no().time(Time::Now),
            Self::StockReason(item) => i(C::Have).thing(Np::Bare(*item)).no(),
            Self::Suggestion(role) => assertion(C::Know).agent(Np::The(*role)).thing(Np::The(C::Thing))
                .verb_group(None, None, Modality::May).certainty(Certainty::Think),
            Self::UnknownPlace(_) | Self::UnknownHours(_) | Self::UnknownManager { .. } | Self::UnknownOwner(_) | Self::NoRecord | Self::NoReason =>
                Say::bare(Act::Assert).certainty(Certainty::DontKnow),
            Self::NobodySays => {
                // nobody says (an unknown agent) with the listener as the topic: "Nobody says much about you."
                let plan = i(C::Say).agent(Np::Unknown).register(reg).plan();
                let m = mcl::Message {
                    nodes: vec![
                        Node::Ev { concept: C::Say.mcl(), roles: vec![(Role::Agent, NodeId(1)), (Role::Topic, NodeId(2))], attrs: Attrs { negative: true, tense: Some((Tense::Now, None)), ..Attrs::NONE } },
                        Node::En(Ent::Unknown),
                        Node::En(Ent::Addressee),
                    ],
                    names: Vec::new(),
                    ..Say::bare(Act::Assert).message()
                };
                return with_message(plan, m);
            }
            Self::WhichItem => return super::say::which_item(reg),
            Self::WhichJob => return super::say::which_of(C::Job, reg),
            _ => Say::bare(self.act()),
        };
        say.register(reg).plan()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_says_much_of_the_listener_is_a_message_and_a_sentence() {
        use crate::english::compose::Style;
        use crate::english::constructions::{nobody, say, Who};
        fn no_sex(_: &Ent) -> Option<bool> {
            None
        }
        let plan = Response::NobodySays.plan(Register::Plain);
        let m = plan.utt.content.unwrap().frame.unwrap().message.unwrap();
        assert!(m.validate().is_ok(), "{m:?}");
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &no_sex, name: &nobody };
        assert_eq!(say(&m, &who, Style { contract: true }).unwrap(), "Nobody says much about you.");
        let mut affirmative = m.clone();
        if let mcl::Node::Ev { attrs, .. } = &mut affirmative.nodes[0] {
            attrs.negative = false;
        }
        assert_ne!(say(&affirmative, &who, Style { contract: true }).ok().as_deref(), Some("Nobody says much about you."));
    }

    #[test]
    fn public_schedule_meaning_preserves_the_named_site_and_each_spoken_time() {
        for (when, open, request, transition, timed) in [
            (Hours::Now, true, false, None, None),
            (Hours::Now, false, false, None, None),
            (Hours::Now, true, true, None, None),
            (Hours::Now, false, true, Some("BusinessOpen"), Some((Role::Time, 8))),
            (Hours::Opening, true, false, Some("BusinessOpen"), Some((Role::Time, 8))),
            (Hours::Night, true, false, None, Some((Role::Until, 23))),
            (Hours::Night, false, false, Some("BusinessClose"), Some((Role::Time, 23))),
        ] {
            let response = Response::Schedule { site: "The Ember Plow".into(), id: 42, opens: 8, closes: 23,
                when, daypart: (when == Hours::Night).then_some(C::Night), open, request };
            let plan = response.plan(Register::Plain);
            let message = plan.utt.content.unwrap().frame.unwrap().message.unwrap();
            assert!(message.validate().is_ok(), "{message:?}");
            let mut events = 0;
            for node in &message.nodes {
                let Node::Ev { concept, roles, attrs } = node else { continue };
                events += 1;
                let theme = roles.iter().find(|(role, _)| *role == Role::Theme).expect("schedule event site").1;
                assert_eq!(message.nodes[theme.0 as usize], Node::En(Ent::Place(42)));
                if matches!(mcl::legend::name_of(*concept), "BusinessOpen" | "BusinessClose") {
                    assert_eq!(attrs.aspect, Some(Aspect::Habit));
                }
            }
            assert_eq!(events, if transition.is_some() && when != Hours::Opening { 2 } else { 1 });
            let decoded = mcl::Message::from_bytes(&message.to_bytes()).expect("schedule wire round trip");
            assert_eq!(decoded, *message);
            if matches!(when, Hours::Now | Hours::Night) && transition.is_none() {
                let gist = mcl::gist::Gist::of_wide(&decoded).expect("current schedule gist");
                assert_eq!(gist.place, mcl::gist::Site::At(kernel::PlaceId(42)));
                if when == Hours::Night && open {
                    assert_eq!(gist.time, mcl::gist::Moment::ClockHour(23));
                }
            }
            if when == Hours::Opening {
                let gist = mcl::gist::Gist::of_wide(&message).expect("opening schedule gist");
                assert_eq!(gist.place, mcl::gist::Site::At(kernel::PlaceId(42)));
                assert_eq!(gist.time, mcl::gist::Moment::ClockHour(8));
            }
            assert_eq!(message.nodes.iter().find_map(|node| match node {
                Node::Ev { concept, .. } => {
                    let name = mcl::legend::name_of(*concept);
                    matches!(name, "BusinessOpen" | "BusinessClose").then_some(name)
                }
                _ => None,
            }), transition, "{message:?}");
            let exact = message.nodes.iter().find_map(|node| {
                let Node::Ev { roles, .. } = node else { return None };
                roles.iter().find_map(|(role, id)| match &message.nodes[id.0 as usize] {
                    Node::En(Ent::Desc { concept, count: Some(hour), .. })
                        if mcl::legend::name_of(*concept) == "ClockHour" => Some((*role, *hour)),
                    _ => None,
                })
            });
            assert_eq!(exact, timed, "{message:?}");
            let refused_now = message.nodes.iter().any(|node| matches!(node,
                Node::Ev { concept, attrs, roles }
                    if *concept == C::Open.mcl() && attrs.negative
                        && attrs.modality == Modality::Can
                        && attrs.tense == Some((Tense::Now, None))
                        && roles.iter().any(|(role, id)| *role == Role::Agent
                            && message.nodes[id.0 as usize] == Node::En(Ent::Speaker))
            ));
            assert_eq!(refused_now, when == Hours::Now && !open && request, "{message:?}");
        }
    }
}
