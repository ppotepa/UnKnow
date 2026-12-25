//! What the one asked thinks of a person, asked by a quality, by trust or by the tie of the two (switch `focus`, packet
//! NT11): "Is she kind?", "Do you trust him?", "Are you two friends?". The view is the resident's own, from its liking
//! and its trust (`answers/opinion.rs`), said as a view and never as a fact of the person, and only to one it is told to
//! (`people::tells`).
use kernel::PersonId;
use know::context::{Context, RefFilter, RefKind, Resolve};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::mcl::{legend, Act as MAct, Attrs, Certainty as MCertainty, Ent, Message, Modality, Node, NodeId, Role, Source as MSource, Tense};
use lingua::response::Response;
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use crate::answers::opinion::{self, Feeling, Tells, Tie};
use crate::answers::own::Ask;
use crate::answers::people::LIKED_AT;
use crate::answers::Said as _;

/// Qualities with a good and a bad side that are a state of the body, the purse or the hour: what one thinks of a person
/// says nothing of them.
const STATES: [&str; 13] = ["Fine", "Sick", "Healthy", "Tired", "Hungry", "Dead", "Alive", "Asleep", "Awake", "Drunk", "Free", "Late", "Ready"];

/// What is asked about a person.
enum Asked<'m> {
    /// "Is she kind?": the quality's node, and whether it is a good one.
    Quality(&'m Node, bool),
    /// "Do you trust him?", "Do you rely on her?"
    Trust,
    /// "Are you two friends?", "Is she your friend?"
    Friend,
}

/// The third person the talk is about: whom "you two" or "you and him" means when nobody is named.
pub(crate) fn in_focus(ctx: &Context, me: PersonId, asker: PersonId) -> Option<PersonId> {
    let third = |k: &RefKind| match k {
        RefKind::Person(p) if *p != me && *p != asker => Some(*p),
        _ => None,
    };
    match ctx.resolve_scored(RefFilter::Person) {
        Resolve::One(k) => third(&k),
        Resolve::Ambiguous(among) => {
            let mut thirds = among.iter().filter_map(third);
            thirds.next().filter(|_| thirds.next().is_none())
        }
        Resolve::None => None,
    }
}

/// The one of a trade the resident has met: a name is said from what it knows, never from the town's books.
fn of_trade(a: &Ask, trade: lingua::mcl::Concept) -> Option<PersonId> {
    a.g.sim.world().people.iter()
        .find(|p| p.id != a.me && p.id != a.asker && crate::concepts::mcl_of_trade(&p.trade) == Some(trade)
            && a.g.soc.minds.relation(a.me, p.id).familiarity > 0)
        .map(|p| p.id)
}

/// The person asked about and what of them, when the line is one of this file's. `focus` is the person the talk is about.
fn read<'m>(a: &Ask, m: &'m Message, focus: Option<PersonId>) -> Option<(PersonId, Asked<'m>)> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskIf || attrs.modality != Modality::None || matches!(attrs.tense, Some((Tense::Past | Tense::Future, _))) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|x| x.0 == r).and_then(|x| m.nodes.get(usize::from(x.1.0)));
    let person = |n: &Node| {
        let who = match n {
            Node::En(Ent::Person(p)) => Some(PersonId(*p)),
            Node::En(Ent::Name(k)) => {
                let name = m.names.get(usize::from(*k))?;
                crate::hear::met(&a.g.sim.world().people, &a.g.soc.minds, a.me)(name)
            }
            _ => None,
        };
        who.filter(|&p| p != a.me && p != a.asker && p.index() < a.g.sim.world().people.len())
    };
    match legend::name_of(*concept) {
        "Rely" | "Trust" if !attrs.negative && at(Role::Agent) == Some(&Node::En(Ent::Addressee)) => {
            Some((at(Role::Patient).or_else(|| at(Role::Theme)).and_then(person)?, Asked::Trust))
        }
        // the same, as the reader gives it: the trust one has of a person
        "Have" if !attrs.negative && at(Role::Agent) == Some(&Node::En(Ent::Addressee)) => {
            let Node::En(Ent::Desc { concept, of: Some(of), .. }) = at(Role::Theme)? else { return None };
            if legend::name_of(*concept) != "Trust" {
                return None;
            }
            let whom = match m.nodes.get(usize::from(of.0))? {
                Node::En(Ent::Unknown) => focus?,
                named => person(named)?,
            };
            Some((whom, Asked::Trust))
        }
        "Be" if at(Role::Place).is_none() && at(Role::Time).is_none() => {
            let theme = at(Role::Theme)?;
            let quality = at(Role::Quality)?;
            let (word, of) = match quality {
                Node::En(Ent::Desc { concept, of, .. }) => (*concept, *of),
                Node::En(Ent::Kind(concept)) => (*concept, None),
                _ => return None,
            };
            let mine = of.is_some_and(|o| m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Addressee)));
            if legend::name_of(word) == "Friend" && !attrs.negative {
                // "Are you and the smith friends?", "Are you two friends?": the other one is the side. Or a person asked
                // whether they are a friend of the one asked.
                let whom = match (theme, at(Role::Side)) {
                    (Node::En(Ent::Addressee), Some(Node::En(Ent::Unknown))) => focus?,
                    (Node::En(Ent::Addressee), Some(Node::En(Ent::Desc { concept, of: None, .. }))) => of_trade(a, *concept)?,
                    (Node::En(Ent::Addressee), Some(side)) => person(side)?,
                    (other, None) if mine => person(other)?,
                    _ => return None,
                };
                return Some((whom, Asked::Friend));
            }
            if of.is_some() || STATES.contains(&legend::name_of(word)) {
                return None;
            }
            // the side of the quality, read as of the listener: the line with the person as "you" and nothing denied
            let whom = person(theme)?;
            let mut mirrored = m.clone();
            let id = roles.iter().find(|x| x.0 == Role::Theme)?.1;
            *mirrored.nodes.get_mut(usize::from(id.0))? = Node::En(Ent::Addressee);
            if let Some(Node::Ev { attrs, .. }) = mirrored.nodes.first_mut() {
                attrs.negative = false;
            }
            Some((whom, Asked::Quality(quality, crate::answers::statement::listener_side(&mirrored)?)))
        }
        _ => None,
    }
}

/// "NAME is my friend.", "I think NAME is kind.": one statement of what a person is, with the node of the quality; `mine`
/// makes it "my".
fn is(name: &str, quality: Node, mine: bool, no: bool, certainty: MCertainty, reg: Register) -> Option<SpeechPlan> {
    let attrs = Attrs { negative: no, ..Attrs::NONE };
    let mut nodes = vec![
        Node::Ev { concept: legend::concept("Be")?, roles: vec![(Role::Theme, NodeId(1)), (Role::Quality, NodeId(2))], attrs },
        Node::En(Ent::Name(0)),
        quality,
    ];
    if mine {
        if let Node::En(Ent::Desc { of, given, .. }) = &mut nodes[2] {
            *of = Some(NodeId(3));
            *given = true;
        }
        nodes.push(Node::En(Ent::Speaker));
    }
    let m = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty, source: MSource::None, nodes, names: vec![name.to_string()] }.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

/// The kept-back answer of one who tells nothing to this asker.
fn kept(a: &Ask, tells: Tells) -> SpeechPlan {
    if tells == Tells::Not {
        Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).because(crate::answers::own::why_not(a.me, a.asker, a.g)).register(Register::Polite).said()
    } else {
        cannot_say(a)
    }
}

/// "I can't say.": there is no view to give.
fn cannot_say(a: &Ask) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Say).agent(Np::Speaker).negated(true).verb_group(None, None, Modality::Can).register(a.reg).said()
}

fn name_of(a: &Ask, who: PersonId) -> Option<String> {
    a.g.sim.world().people.get(who.index()).map(|p| p.name.clone())
}

/// The trust in a person, when it is told and there is a view of it.
fn trust_told(a: &Ask, tie: &Tie) -> Option<bool> {
    let r = a.g.soc.minds.relation(a.me, tie.whom);
    (tie.tells == Tells::Openly && tie.feeling != Feeling::Unknown && r.trust.abs() >= LIKED_AT).then_some(r.trust > 0)
}

/// "I trust Yora.": the fixed words of a trust that is told.
pub(crate) fn words(a: &Ask, m: &Message, focus: Option<PersonId>) -> Option<Response> {
    let (whom, Asked::Trust) = read(a, m, focus)? else { return None };
    let yes = trust_told(a, &opinion::of(a.me, whom, a.asker, a.g))?;
    Some(Response::Trusts { name: name_of(a, whom)?, yes })
}

/// Every other answer of this file.
pub(crate) fn answer(a: &Ask, m: &Message, focus: Option<PersonId>) -> Option<SpeechPlan> {
    let (whom, asked) = read(a, m, focus)?;
    let tie = opinion::of(a.me, whom, a.asker, a.g);
    let name = name_of(a, whom)?;
    if tie.tells != Tells::Openly {
        return Some(kept(a, tie.tells));
    }
    if let (Asked::Friend, Some(kin)) = (&asked, tie.kin) {
        let kin = match kin {
            world::Kin::Spouse => Concept::Spouse,
            world::Kin::Child => Concept::Child,
            world::Kin::Parent => Concept::Parent,
            world::Kin::Sibling => Concept::Sibling,
        };
        let node = Node::En(Ent::Desc { concept: kin.mcl(), count: None, qualities: Vec::new(), of: None, given: false });
        return is(&name, node, true, false, MCertainty::Sure, a.reg);
    }
    if tie.feeling == Feeling::Unknown {
        return Some(Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(name)).no().register(a.reg).said());
    }
    match asked {
        // a trust that is told is said in its fixed words
        Asked::Trust => trust_told(a, &tie).is_none().then(|| cannot_say(a)),
        _ if tie.feeling == Feeling::Neutral => Some(cannot_say(a)),
        Asked::Friend => {
            let node = Node::En(Ent::Desc { concept: legend::concept("Friend")?, count: None, qualities: Vec::new(), of: None, given: false });
            is(&name, node, true, tie.feeling == Feeling::Cool, MCertainty::Think, a.reg)
        }
        // warm agrees with a good quality, cool with a bad one
        Asked::Quality(quality, good) => is(&name, quality.clone(), false, good != (tie.feeling == Feeling::Warm), MCertainty::Think, a.reg),
    }
}
