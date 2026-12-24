//! The act of a clause by what it says: a favour asked, a deed promised, offered or put forward; and who a question or a name
//! is about.

use crate::mcl::{self, Message, Node};

/// The message with its event as the plain deed asked for: the modal of "Can I buy bread?" is carried by the request itself.
pub(super) fn without_modal(m: &Message) -> Message {
    let mut out = m.clone();
    if let Some(Node::Ev { attrs, .. }) = out.nodes.first_mut() {
        attrs.modality = mcl::Modality::None;
        attrs.tense = None;
    }
    out.canonical()
}

/// The clause with an unknown for each role its verb needs and the line leaves to the listener: from whom a thing is borrowed,
/// whom one lies to, where one arrives. What is done, given, said or asked is no such role: without it the line is cut short.
pub(super) fn completed(open: Message, asks: bool) -> Message {
    let mut m = the_thing_given(to_the_person(open, asks));
    for _ in 0..3 {
        let whole = Message { act: mcl::Act::AskIf, ..m.clone() }.validate();
        let Err(mcl::Invalid::NeedsRole(_, word)) = whole else { break };
        let role = match word.split('|').next() {
            Some("source") => mcl::Role::Source,
            Some("recipient") => mcl::Role::Recipient,
            Some("goal") => mcl::Role::Goal,
            Some("place") => mcl::Role::Place,
            // "Who told you?", "Did you lie to me?": of what is known from the talk
            Some("topic") if asks && word == "topic" => mcl::Role::Topic,
            _ => break,
        };
        let Ok(id) = u8::try_from(m.nodes.len()) else { break };
        let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() else { break };
        if roles.is_empty() || roles.iter().any(|(r, _)| *r == role) {
            break;
        }
        // "Give me": the one it is for is said, and the thing is what is missing
        let given = roles.iter().find(|(r, _)| *r == mcl::Role::Theme).map(|(_, id)| usize::from(id.0));
        let next = mcl::NodeId(id);
        roles.push((role, next));
        if role == mcl::Role::Recipient && given.is_some_and(|i| matches!(m.nodes.get(i), Some(Node::En(mcl::Ent::Speaker | mcl::Ent::Addressee)))) {
            if let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() {
                roles.pop();
            }
            break;
        }
        m.nodes.push(Node::En(mcl::Ent::Unknown));
    }
    m
}

/// "I will bring bread tomorrow.": of a verb that takes one and a thing, a lone thing is what is given and nobody it is for.
fn the_thing_given(mut m: Message) -> Message {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return m };
    if roles.iter().any(|(r, _)| *r == mcl::Role::Theme) {
        return m;
    }
    let ware = |id: &mcl::NodeId| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(mcl::Ent::Desc { concept, .. })) => mcl::legend::get(*concept).is_some_and(|e| matches!(e.class, mcl::legend::Class::Thing | mcl::legend::Class::Material)),
        _ => false,
    };
    let at = roles.iter().position(|(r, id)| matches!(r, mcl::Role::Recipient | mcl::Role::Goal) && ware(id));
    if let (Some(i), Some(Node::Ev { roles, .. })) = (at, m.nodes.first_mut()) {
        roles[i].0 = mcl::Role::Theme;
    }
    m
}

/// "What did Kas give you?", "Who told you?": with the thing asked or left open, a person after a verb of giving or telling is
/// the one who got it.
fn to_the_person(mut m: Message, asks: bool) -> Message {
    let person = |id: &mcl::NodeId| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(mcl::Ent::Speaker | mcl::Ent::Addressee | mcl::Ent::Name(_) | mcl::Ent::Person(_))));
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return m };
    let takes = matches!(mcl::legend::name_of(*concept), "Give" | "Tell" | "Bring" | "Sell" | "Pay" | "Lend" | "Ask");
    let free = !roles.iter().any(|(r, _)| *r == mcl::Role::Recipient);
    let at = roles.iter().position(|(r, id)| matches!(r, mcl::Role::Theme | mcl::Role::Topic) && person(id));
    if let (true, true, true, Some(i)) = (asks, takes, free, at) {
        if let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() {
            roles[i].0 = mcl::Role::Recipient;
        }
    }
    m
}

/// "How much will you give me for a hide?": what is given for is the thing, and the sum is what is asked; a thing the line
/// leaves out is the one spoken of.
pub(super) fn sum_of(m: &Message) -> Option<Message> {
    let mut out = m.clone();
    let id = mcl::NodeId(u8::try_from(m.nodes.len()).ok()?);
    let Some(Node::Ev { concept, roles, .. }) = out.nodes.first_mut() else { return None };
    let thing = mcl::legend::signature(*concept).needs.iter().any(|n| n.contains(&mcl::Role::Theme));
    if thing && !roles.iter().any(|(r, _)| *r == mcl::Role::Theme) {
        match roles.iter_mut().find(|(r, _)| *r == mcl::Role::Purpose) {
            Some(role) => role.0 = mcl::Role::Theme,
            None => {
                roles.push((mcl::Role::Theme, id));
                out.nodes.push(Node::En(mcl::Ent::Unknown));
            }
        }
    }
    Some(out)
}

/// The roles of a question word for a verb, the likeliest first: "where" of a verb that needs a goal asks for the goal.
pub(super) fn likeliest(m: &Message, roles: Vec<mcl::Role>) -> Vec<mcl::Role> {
    let Some(Node::Ev { concept, .. }) = m.nodes.first() else { return roles };
    let goal = mcl::legend::signature(*concept).needs.iter().any(|n| n.contains(&mcl::Role::Goal));
    if roles.first() == Some(&mcl::Role::Place) && goal && mcl::legend::name_of(*concept) != "Come" {
        return vec![mcl::Role::Goal, mcl::Role::Place, mcl::Role::Source];
    }
    roles
}

/// Whether an event is a favour for the speaker: the addressee does it, or the speaker does it and the addressee takes no
/// part in it ("Can I help you?" is an offer, not a request); a negated or an ongoing event asks for no favour.
pub(super) fn asks_a_favour(m: &Message) -> bool {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return false };
    if attrs.negative || attrs.aspect.is_some() || roles.len() < 2 {
        return false;
    }
    let at = |id: &mcl::NodeId| m.nodes.get(usize::from(id.0));
    let Some(agent) = roles.iter().find(|(r, _)| *r == mcl::Role::Agent).and_then(|(_, id)| at(id)) else { return false };
    match agent {
        Node::En(mcl::Ent::Addressee) => true,
        Node::En(mcl::Ent::Speaker) => !roles.iter().any(|(_, id)| matches!(at(id), Some(Node::En(mcl::Ent::Addressee)))),
        _ => false,
    }
}

/// To work, at a time or a place and for no one named, is what one's own day holds: "Will you work tomorrow?" asks no favour.
pub(super) fn own_day(m: &Message) -> bool {
    matches!(m.nodes.first(), Some(Node::Ev { concept, roles, .. }) if mcl::legend::name_of(*concept) == "Labour"
        && roles.iter().all(|(r, _)| matches!(r, mcl::Role::Agent | mcl::Role::Time | mcl::Role::Place)))
}

/// "Can you mend the axe near the door?": a deed the addressee does for the speaker is asked for; a state is only asked about
/// ("Can I trust him?").
pub(super) fn favour(m: Message) -> Message {
    // leave is asked to be somewhere ("Can I sleep here?")
    let placed = matches!(m.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, _)| *r == mcl::Role::Place));
    // nor is what one must or should do ("Must I pay for it?")
    // and to have a thing ("Can I have it?"); how one stands to another is no thing ("Can I trust him?")
    let related = |id: &mcl::NodeId| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(mcl::Ent::Desc { concept, .. })) if mcl::legend::get(*concept).is_some_and(|e| e.class == mcl::legend::Class::Relation));
    let had = matches!(m.nodes.first(), Some(Node::Ev { concept, roles, .. }) if mcl::legend::name_of(*concept) == "Have" && !roles.iter().any(|(_, id)| related(id)));
    let state = matches!(m.nodes.first(), Some(Node::Ev { concept, attrs, .. })
        if mcl::implied::is_state(*concept) && !placed && !had || matches!(attrs.modality, mcl::Modality::Must | mcl::Modality::Should));
    let asked = Message { act: mcl::Act::Request, certainty: mcl::Certainty::Sure, ..m.clone() };
    let foretold = own_day(&m) && matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.modality == mcl::Modality::None);
    if !state && !foretold && asks_a_favour(&asked) && asked.validate().is_ok() { asked } else { m }
}

/// Whether the one addressed has a part in the deed ("sell you bread").
pub(super) fn serves_addressee(m: &Message) -> bool {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    roles.iter().any(|(_, id)| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(mcl::Ent::Addressee))))
}

/// Whether a deed the speaker asks leave for is one done for the other: "Shall I sell you bread?", "Shall I bring wood?".
pub(super) fn a_service(m: &Message) -> bool {
    let fetches = matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if matches!(mcl::legend::name_of(*concept), "Bring" | "Give" | "Repair"));
    fetches || serves_addressee(m)
}

/// "Make me a spear.": nothing is made, built or mended out of or into the speaker, so a person standing where the thing
/// should be is the one the deed is for, and what stands as its source or place is the thing.
pub(super) fn made_for(m: &mut Message) {
    let person: Vec<bool> = m.nodes.iter().map(|n| matches!(n, Node::En(mcl::Ent::Speaker))).collect();
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first_mut() else { return };
    if !matches!(mcl::legend::name_of(*concept), "Make" | "Build" | "Repair") {
        return;
    }
    let said = |id: &mcl::NodeId| person.get(usize::from(id.0)) == Some(&true);
    let Some(who) = roles.iter().position(|(r, id)| *r == mcl::Role::Theme && said(id)) else { return };
    let Some(thing) = roles.iter().position(|(r, _)| matches!(r, mcl::Role::Source | mcl::Role::Place)) else { return };
    roles[who].0 = mcl::Role::Beneficiary;
    roles[thing].0 = mcl::Role::Theme;
    roles.sort_by_key(|(r, _)| *r as u8);
}

/// "Will you see the river?": a perception, a state or an arrival is not done on request; it is asked about, in the future.
pub(super) fn foreseen(m: &Message) -> Option<Message> {
    let mut out = m.clone();
    let Some(Node::Ev { concept, attrs, .. }) = out.nodes.first_mut() else { return None };
    if m.act != mcl::Act::Request || !matches!(mcl::legend::name_of(*concept), "See" | "Hear" | "Know" | "Need" | "Arrive" | "Feel") {
        return None;
    }
    attrs.tense = Some((mcl::Tense::Future, None));
    out.act = mcl::Act::AskIf;
    out.validate().is_ok().then_some(out)
}

/// The act of a deed taken up, where a sale to the addressee is offered to them ("I will sell you flour.").
fn offered(act: mcl::Act, m: &Message) -> mcl::Act {
    let sells = matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if mcl::legend::name_of(*concept) == "Sell");
    if sells && act == mcl::Act::Promise { mcl::Act::Offer } else { act }
}

/// "I won't bring bread.", "I can't pay that.": a deed of the speaker's own that they will not or cannot do is refused, and
/// what is refused is the deed itself. An ability with no one to serve ("I can't swim.") is only told, and so is what one
/// was not able to do ("I couldn't build.").
fn refused(m: &Message) -> Option<Message> {
    let mut out = m.clone();
    let Some(Node::Ev { concept, roles, attrs }) = out.nodes.first_mut() else { return None };
    let deed = matches!(mcl::legend::name_of(*concept), "Kill" | "Hunt" | "Cut" | "Bring" | "Build" | "Make" | "Repair" | "Sell" | "Buy" | "Give" | "Lend" | "Pay"
        | "Labour" | "Do" | "Take" | "Aid" | "Tell" | "Accept");
    let will = attrs.modality == mcl::Modality::None && attrs.tense.is_some_and(|t| t.0 == mcl::Tense::Future);
    let own = roles.iter().any(|(r, id)| *r == mcl::Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(mcl::Ent::Speaker)));
    let past = attrs.tense.is_some_and(|t| t.0 == mcl::Tense::Past);
    if m.act != mcl::Act::Assert || !deed || !own || past || !attrs.negative || attrs.aspect.is_some() || !(will || attrs.modality == mcl::Modality::Can) {
        return None;
    }
    (attrs.negative, attrs.modality) = (false, mcl::Modality::None);
    Some(Message { act: mcl::Act::Refuse, ..out })
}

/// The promise of a deed of the speaker's own that no request or trade holds: "I will take it.", "I will go to the mill.",
/// "I will be there.".
fn promised(m: &Message) -> Option<mcl::Act> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let name = mcl::legend::name_of(*concept);
    let place = roles.iter().any(|(r, _)| *r == mcl::Role::Place);
    let deed = matches!(name, "Take" | "Do" | "Go" | "Come" | "Aid" | "Stay" | "Wait" | "Return" | "Talk" | "Tell" | "Ask" | "Sleep") || (name == "Be" && place);
    let plain = !attrs.negative && attrs.aspect.is_none() && attrs.modality == mcl::Modality::None;
    let later = attrs.tense.is_some_and(|t| t.0 == mcl::Tense::Future);
    let own = roles.iter().find(|(r, _)| matches!(r, mcl::Role::Agent | mcl::Role::Theme)).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let own = matches!(own, Some(Node::En(mcl::Ent::Speaker)));
    // "I can do it.": of a deed that was spoken of, the ability is an offer; "I can cut wood." only tells one
    let spoken_of = roles.iter().any(|(r, id)| *r == mcl::Role::Theme
        && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(mcl::Ent::Unknown | mcl::Ent::Thing(_) | mcl::Ent::Desc { given: true, .. }))));
    if name == "Do" && spoken_of && own && !attrs.negative && attrs.aspect.is_none() && attrs.modality == mcl::Modality::Can {
        return Some(mcl::Act::Offer);
    }
    // "I can help you.", "I can make a table for you.": what one can do for the other is offered
    let for_you = roles.iter().any(|(r, id)| *r != mcl::Role::Topic && m.nodes.get(usize::from(id.0)) == Some(&Node::En(mcl::Ent::Addressee)));
    let served = matches!(name, "Aid" | "Make" | "Build" | "Repair" | "Bring" | "Do" | "Give" | "Tell");
    // "I can bring wood tomorrow.": an offer with its day set is a promise, and can be kept or broken
    if matches!(name, "Bring" | "Give") && (later || roles.iter().any(|(r, _)| *r == mcl::Role::Time)) && own && !attrs.negative
        && attrs.aspect.is_none() && attrs.modality == mcl::Modality::Can && !roles.iter().any(|(r, _)| *r == mcl::Role::Amount) {
        return Some(mcl::Act::Promise);
    }
    if served && for_you && own && !attrs.negative && attrs.aspect.is_none() && attrs.modality == mcl::Modality::Can {
        return Some(mcl::Act::Offer);
    }
    (deed && plain && later && own).then_some(mcl::Act::Promise)
}

/// A statement of the speaker's own deed in the future or with "can" promises, offers or refuses it (docs/lingua.md 22.14), and "we
/// should ..." proposes it: the statement with that act; none when it only tells. `modal` is the modal of the clause and `who` its
/// subject.
pub(super) fn taken_up(open: &Message, modal: &str, who: &[String]) -> Option<Message> {
    let denied = matches!(open.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative);
    let act = if matches!(modal, "should" | "could") && !denied && who.len() == 1 && who[0].eq_ignore_ascii_case("we") {
        Some(mcl::Act::Propose)
    } else {
        // "I can bring wood tomorrow.": the day set makes the offer a promise
        promised(open).filter(|act| *act == mcl::Act::Promise).or_else(|| crate::english::frame::takes_up(open).map(|act| offered(act, open))).or_else(|| promised(open))
    };
    act.map(|act| Message { act, ..open.clone() }).or_else(|| refused(open)).filter(|m| m.validate().is_ok())
}

/// "Who is Bran?", "What is a wolf?", "What is your problem?": the question is what the one named, or the kind named, is; the asked thing is what is
/// said of it.
pub(super) fn about_the_named(m: Message) -> Message {
    let at = |r: mcl::Role| match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().position(|(x, _)| *x == r),
        _ => None,
    };
    let (Some(t), Some(q)) = (at(mcl::Role::Theme), at(mcl::Role::Quality)) else { return m };
    let mut out = m.clone();
    let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() else { return m };
    let node = |i: usize| m.nodes.get(usize::from(roles[i].1 .0));
    let named = match node(q) {
        Some(Node::En(mcl::Ent::Name(_) | mcl::Ent::Entry(_) | mcl::Ent::Kind(_))) => true,
        Some(Node::En(mcl::Ent::Desc { given, of, .. })) => !given || of.is_some(),
        _ => false,
    };
    if named && matches!(node(t), Some(Node::En(mcl::Ent::Asked))) {
        (roles[t].1, roles[q].1) = (roles[q].1, roles[t].1);
        return out.canonical();
    }
    m
}

/// A number of coins is an amount of money, wherever a line says it ("Can you lend me ten coins?").
pub(super) fn counted_coins(m: &mut Message) {
    let coin = mcl::legend::concept("Coin");
    for node in &mut m.nodes {
        if let Node::En(mcl::Ent::Desc { concept, count: Some(n), qualities, of: None, .. }) = node {
            if Some(*concept) == coin && qualities.is_empty() {
                *node = Node::Nu { n: u32::from(*n), coins: true };
            }
        }
    }
}

/// "I am Tom.", "My full name is Oren Vale.": the name one has.
pub(super) fn told_name(m: Message) -> Message {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return m };
    let of = |r: mcl::Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| Some((*id, m.nodes.get(usize::from(id.0))?)));
    let (Some((theme, who)), Some((name, Node::En(mcl::Ent::Name(_))))) = (of(mcl::Role::Theme), of(mcl::Role::Quality)) else { return m };
    let who = match who {
        Node::En(mcl::Ent::Speaker) => theme,
        Node::En(mcl::Ent::Desc { concept, of: Some(holder), .. })
            if mcl::legend::name_of(*concept) == "Name" && matches!(m.nodes.get(usize::from(holder.0)), Some(Node::En(mcl::Ent::Speaker))) => *holder,
        _ => return m,
    };
    let Some(have) = mcl::legend::concept("Have") else { return m };
    if roles.len() != 2 || attrs.negative {
        return m;
    }
    let event = Node::Ev { concept: have, roles: vec![(mcl::Role::Agent, who), (mcl::Role::Theme, name)], attrs: *attrs };
    let mut out = m.clone();
    out.nodes[0] = event;
    out.canonical()
}

/// The force of an act with no deed of its own, which would else be told as a statement: an acceptance, a refusal,
/// and "Never mind.", which the older readers hear as an exclamation.
pub(super) fn bare_act(m: &Message) -> Option<crate::english::Act> {
    let [Node::En(_)] = m.nodes.as_slice() else { return None };
    match m.act {
        mcl::Act::Accept => Some(crate::english::Act::Accept),
        mcl::Act::Refuse | mcl::Act::Deny => Some(crate::english::Act::Refuse),
        mcl::Act::Cancel => Some(crate::english::Act::Exclaim),
        _ => None,
    }
}
