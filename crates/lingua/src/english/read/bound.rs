//! The message a reading carries beside its clause, told whom a pronoun of the line stands for. A construction leaves "she" open
//! in both; the talk settles the clause ([`super::pointed::settle`] and the records), and here the message is settled with it,
//! so that an answer made from the message is about the same person as one made from the clause.

use super::{Analysis, Arg, Concept, Content};
use crate::mcl::{Ent, Message, Node, NodeId, Role, MAX_NAMES};

/// The slots of a clause a person can stand in, as they are before the talk settles them.
#[derive(Clone)]
pub(super) struct Slots([Arg; 4]);

fn slots(c: &Content) -> [&Arg; 4] {
    [&c.agent, &c.patient, &c.thing, &c.owner]
}

/// The slots of every clause of a line, the readings before the sentences.
pub(super) fn before(a: &Analysis) -> Vec<Option<Slots>> {
    a.readings.iter().chain(&a.sentences).map(|r| r.utt.content.as_ref().map(|c| Slots(slots(c).map(Arg::clone)))).collect()
}

/// Puts each person the talk settled in a clause in the place its message left open.
pub(super) fn carry(before: &[Option<Slots>], a: &mut Analysis) {
    for (was, r) in before.iter().zip(a.readings.iter_mut().chain(a.sentences.iter_mut())) {
        let (Some(was), Some(c)) = (was, r.utt.content.as_mut()) else { continue };
        let settled: Vec<(usize, Arg, bool)> = slots(c).into_iter().zip(&was.0).enumerate()
            .filter(|(_, (now, was))| matches!(was, Arg::Unknown | Arg::Third(_) | Arg::Thing { concept: Concept::Thing, .. }) && (person(now) || named_thing(now)))
            .map(|(i, (now, was))| (i, now.clone(), matches!(was, Arg::Third(_))))
            .collect();
        let Some(held) = c.frame.as_mut().and_then(|f| f.message.as_mut()) else { continue };
        for (slot, who, pronoun) in settled {
            if let Some(m) = with_person(held, slot, &who, pronoun) {
                **held = m;
            }
        }
    }
}

/// Puts the place of the talk where a question about being "here", or a line about coming "here" or "in", leaves its place open:
/// a row reads the word and cannot know the place, which the context gives.
pub(super) fn here(text: &str, a: &mut Analysis, place: Option<u32>) {
    let words: Vec<String> = text.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect();
    let said = words.iter().any(|w| w == "here") || words.windows(2).any(|w| matches!(w[0].as_str(), "come" | "came") && w[1] == "in");
    let Some(place) = place.filter(|_| said) else { return };
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
        let Some(c) = r.utt.content.as_mut() else { continue };
        let Some(held) = c.frame.as_mut().and_then(|f| f.message.as_mut()) else { continue };
        if let Some(m) = at_place(held, place) {
            **held = m;
            if c.place == Arg::Unknown {
                c.place = Arg::None;
            }
        }
    }
}

/// Puts the place an earlier clause named where a later one ends in "there" and leaves its place open.
pub(super) fn there(text: &str, earlier: &[crate::speech_plan::Reading], a: &mut Analysis) {
    if !text.trim_end().trim_end_matches(['.', '!', '?']).to_lowercase().ends_with(" there") {
        return;
    }
    let named = |p: &Arg| matches!(p, Arg::Thing { concept, .. } if *concept != Concept::Place);
    let Some(place) = earlier.iter().rev().find_map(|r| r.utt.content.as_ref().map(|c| c.place.clone()).filter(named)) else { return };
    let open = |p: &Arg| matches!(p, Arg::None | Arg::Unknown | Arg::Thing { concept: Concept::Place, referent: None, .. });
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
        let Some(c) = r.utt.content.as_mut().filter(|c| open(&c.place)) else { continue };
        c.place = place.clone();
        let Some(held) = c.frame.as_mut().and_then(|f| f.message.as_mut()) else { continue };
        if let Some(m) = named_place(held, &place) {
            **held = m;
        }
    }
}

/// The message with its open place or goal said as `place`; none when it has none.
fn named_place(m: &Message, place: &Arg) -> Option<Message> {
    let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
    let Arg::Thing { concept, referent, .. } = place else { return None };
    let ent = match referent {
        Some(id) => Ent::Place(*id),
        None => Ent::Desc { concept: crate::english::adapt::to_legend(*concept)?, count: None, qualities: Vec::new(), of: None, given: true },
    };
    let open = |id: &NodeId| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Unknown));
    let (_, at) = roles.iter().find(|(r, id)| matches!(r, Role::Place | Role::Goal) && open(id))?;
    let mut out = m.clone();
    out.nodes[usize::from(at.0)] = Node::En(ent);
    out.validate().is_ok().then(|| out.canonical())
}

/// The message with `place` as the open place or goal of a coming, or of a being asked about; none when it is no such message.
fn at_place(m: &Message, place: u32) -> Option<Message> {
    let Node::Ev { concept, roles, .. } = m.nodes.first()? else { return None };
    let asks = matches!(m.act, crate::mcl::Act::AskIf | crate::mcl::Act::AskWh);
    match crate::mcl::legend::name_of(*concept) {
        "Come" => {}
        "Be" if asks => {}
        _ => return None,
    }
    let open = |id: &NodeId| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Unknown));
    let (_, at) = roles.iter().find(|(r, id)| matches!(r, Role::Place | Role::Goal) && open(id))?;
    let mut out = m.clone();
    out.nodes[usize::from(at.0)] = Node::En(Ent::Place(place));
    out.validate().is_ok().then(|| out.canonical())
}

/// A thing of a kind, which a message that has only "it" can be told.
fn named_thing(a: &Arg) -> bool {
    matches!(a, Arg::Thing { concept, .. } if *concept != Concept::Thing && !crate::english::lexicon::is_person(*concept))
}

/// "it", as a row writes it: a thing spoken of, and nothing more said of it.
fn is_it(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: true }) if qualities.is_empty() && crate::mcl::legend::name_of(*concept) == "Thing")
}

fn person(a: &Arg) -> bool {
    match a {
        Arg::Name(_) | Arg::Thing { referent: Some(_), .. } => true,
        Arg::Thing { concept, .. } => crate::english::lexicon::is_person(*concept) && *concept != Concept::Person,
        _ => false,
    }
}

/// The message with `who` where it holds nobody in particular in the role of the slot; none when it has no such place.
fn with_person(m: &Message, slot: usize, who: &Arg, pronoun: bool) -> Option<Message> {
    let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
    // a thing with no referent of its own fills an "it" only; what the line leaves unknown stays with the clause
    // a pronoun of the line fills the place its message left unknown, with a kind too
    let kind_only = !pronoun && matches!(who, Arg::Thing { referent: None, .. }) && !person(who);
    let open = |id: &NodeId| m.nodes.get(usize::from(id.0)).is_some_and(|n| is_it(n) || (!kind_only && *n == Node::En(Ent::Unknown)));
    let of_role = |wanted: &[Role]| wanted.iter().find_map(|w| roles.iter().find(|(r, id)| r == w && open(id))).map(|(_, id)| *id);
    // a person fills what the row left unknown, never an "it"
    let unknown_at = |wanted: &[Role]| wanted.iter().find_map(|w| roles.iter().find(|(r, id)| r == w && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Unknown)))).map(|(_, id)| *id);
    let at = match slot {
        0 => of_role(&[Role::Agent, Role::Theme]),
        1 => of_role(&[Role::Recipient, Role::Patient]).or_else(|| if person(who) { unknown_at(&[Role::Theme, Role::Topic]) } else { None }),
        2 => of_role(&[Role::Theme, Role::Patient, Role::Topic, Role::Quality]),
        // "her shop": the holder of a thing the clause names
        _ => m.nodes.iter().find_map(|n| match n {
            Node::En(Ent::Desc { of: Some(id), .. }) if open(id) => Some(*id),
            _ => None,
        }),
    }?;
    let mut out = m.clone();
    let ent = match who {
        Arg::Name(n) => {
            let k = out.names.iter().position(|x| x == n).unwrap_or(out.names.len());
            if k == out.names.len() {
                if k >= MAX_NAMES {
                    return None;
                }
                out.names.push(n.clone());
            }
            Ent::Name(u8::try_from(k).ok()?)
        }
        // "Do you like it?": the very one the talk is about, as `frame` gives it
        Arg::Thing { concept, referent: Some(id), .. } if crate::english::lexicon::is_person(*concept) => Ent::Person(*id),
        Arg::Thing { concept, referent: Some(id), .. } if crate::english::reference::is_place_concept(*concept) => Ent::Place(*id),
        Arg::Thing { referent: Some(id), .. } => Ent::Thing(*id),
        Arg::Thing { concept, .. } => {
            Ent::Desc { concept: crate::english::adapt::to_legend(*concept)?, count: None, qualities: Vec::new(), of: None, given: true }
        }
        _ => return None,
    };
    out.nodes[usize::from(at.0)] = Node::En(ent);
    out.validate().is_ok().then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(text: &str) -> Message {
        Message::parse(text).unwrap()
    }

    #[test]
    fn the_person_a_pronoun_stands_for_is_in_the_message_too() {
        let m = message("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Live agent:n1 place:n2 | n1 En unknown | n2 En asked");
        let ada = with_person(&m, 0, &Arg::Name("Ada".into()), false).unwrap();
        assert_eq!(ada.nodes[1], Node::En(Ent::Name(0)));
        assert_eq!(ada.names, ["Ada"]);
        // the role asked for is left as it is, and a role that somebody fills is not taken
        assert_eq!(ada.nodes[2], Node::En(Ent::Asked));
        assert!(with_person(&ada, 0, &Arg::Name("Bran".into()), false).is_none());
    }

    #[test]
    fn here_is_the_place_of_the_talk_in_a_question_of_being_there() {
        let m = message("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:done | n1 En speaker | n2 En unknown");
        assert_eq!(at_place(&m, 7).unwrap().nodes[2], Node::En(Ent::Place(7)));
        let told = message("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 | n1 En speaker | n2 En unknown");
        assert!(at_place(&told, 7).is_none(), "a statement of being keeps what it leaves open");
        let came = message("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 t:past | n1 En addressee | n2 En unknown");
        assert_eq!(at_place(&came, 7).unwrap().nodes[2], Node::En(Ent::Place(7)));
    }

    #[test]
    fn him_is_the_person_who_stands_by() {
        let mut cx = crate::speech_plan::LanguageContext::everything();
        cx.referents = vec![crate::speech_plan::Referent { id: 4, concept: Concept::Man, person: true, name: Some("Pata".to_string()) }];
        let a = crate::english::read::analyze("Do you know him?", &cx);
        let held = a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref());
        let m = held.expect("the line has a message");
        assert!(m.names.iter().any(|n| n == "Pata"), "{}", m.spell());
        assert!(!m.nodes.contains(&Node::En(Ent::Unknown)), "{}", m.spell());
    }

    #[test]
    fn a_thing_is_left_to_the_clause() {
        assert!(!person(&Arg::Thing { concept: Concept::Bread, det: super::super::Det::The, referent: None }));
        assert!(!person(&Arg::Unknown));
    }
}
