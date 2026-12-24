//! What a speaker says of a question they cannot answer: the question itself under "I don't know".

use super::*;
use crate::mcl::graft::{graft, Graft, Header};
use crate::mcl::Source;

impl Say {
    /// "I don't know where the boar is." for "Where is the boar?" and "I don't know if the smith is a good man." for "Is the
    /// smith a good man?": the line of a speaker who holds no answer, made from the question's own clause so that it reads back
    /// as that question under a denial of knowing. None for a line that is no question, and for a question the message cannot
    /// carry whole (a "why", a role the event lacks): the speaker then says the bare "I don't know." instead.
    pub fn not_known(&self) -> Option<SpeechPlan> {
        match self.act {
            Act::AskIf if !self.neg => self.not_known_if(),
            Act::AskWh(_) if self.lossless() => self.not_known_wh(),
            _ => None,
        }
    }

    /// The question under a doubt ("I am not certain whether the smith is at the inn."): only when the composer words every
    /// part of the question, for a part it cannot word is dropped ("I am not certain whether something is."), and the speaker
    /// then says the bare "I don't know." instead.
    fn not_known_if(&self) -> Option<SpeechPlan> {
        let doubt = Say { act: Act::Assert, certainty: Certainty::DontKnow, command: false, ..self.clone() };
        if !doubt.lossless() {
            return None;
        }
        let (asked, doubted) = (self.message(), doubt.message());
        if !doubtable(&doubted) {
            return None;
        }
        said_text(&doubted, self.register)?;
        // Every role the question fills must be filled in the doubt with the same entity: a part the doubt lost is a part the speaker
        // would leave out of what is not known. The test is on the messages, so a verb whose form changes ("eat", "ate") never fails it.
        let (Some(Node::Ev { roles: asked_roles, .. }), Some(Node::Ev { roles: kept, .. })) = (asked.nodes.first(), doubted.nodes.first()) else { return None };
        let node_of = |m: &Message, id: &NodeId| m.nodes.get(id.0 as usize).cloned();
        let whole = asked_roles.iter().all(|(role, id)| kept.iter().any(|(r, k)| r == role && node_of(&doubted, k) == node_of(&asked, id)));
        whole.then(|| doubt.plan())
    }

    fn not_known_wh(&self) -> Option<SpeechPlan> {
        match self.act {
            Act::AskWh(wh) => not_known_message(self.message(), wh, self.register),
            _ => None,
        }
    }
}

/// "I don't know who hurt Kana.": the open question said back whole, whatever its event is.
pub fn not_known_message(mut question: Message, wh: Wh, register: Register) -> Option<SpeechPlan> {
    let Some(Node::Ev { roles, .. }) = question.nodes.first() else { return None };
    let (role, at) = roles.iter().find_map(|(r, id)| {
        let at = id.0 as usize;
        matches!(question.nodes.get(at), Some(Node::En(Ent::Asked))).then_some((*r, at))
    })?;
    // The role stays open in the clause that is asked for; only a question of its own carries an `Asked`.
    // A "what" asks for a thing, never for how something is: a reading that makes it ask for a quality is not worded.
    if wh == Wh::What && role == Role::Quality {
        return None;
    }
    // A question that keeps nothing of its clause but the open role ("what is") says nothing worth denying.
    let kept = |r: &Role, id: &NodeId| *r != role && *r != Role::Time && id.0 as usize != at && !matches!(question.nodes.get(id.0 as usize), Some(Node::En(Ent::Unknown | Ent::Asked)));
    if !roles.iter().any(|(r, id)| kept(r, id)) {
        return None;
    }
    if !worth_saying(&question) || own_doing(&question) {
        return None;
    }
    question.nodes[at] = Node::En(Ent::Unknown);
    // What is not known is known of now: a clause with no tense is in the present.
    if let Node::Ev { attrs, .. } = &mut question.nodes[0] {
        attrs.tense.get_or_insert((Tense::Now, None));
        attrs.aspect.get_or_insert(Aspect::State);
    }
    let header = Message { act: mcl::Act::Assert, certainty: Certainty::DontKnow, source: Source::None, ..question.clone() };
    let speaker = || Some(Node::En(Ent::Speaker));
    let over = |op: Op, holder: Option<Node>, part: &Message, one_speaker: bool| {
        graft(&Graft { op, holder, holder_names: Vec::new(), parts: &[part], header: Header::Like(&header), intern: false, one_speaker }).ok()
    };
    let asked = over(Op::AsksFor(role), speaker(), &question, false)?;
    let knows = over(Op::Knows, speaker(), &asked, false)?;
    let m = over(Op::Not, None, &knows, true)?.canonical();
    if m.validate().is_err() || !sayable(&m, register) {
        return None;
    }
    let mut plan = Say::new(Act::Assert, EConcept::Know).agent(Np::Speaker).negated(true).certainty(Certainty::DontKnow).register(register).plan();
    match plan.utt.content.as_mut() {
        Some(c) => c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(m)) }),
        None => return None,
    }
    Some(plan)
}

/// Whether a yes-or-no question can be said back under a doubt: every part is known (an unfilled one leaves "whether bread is"),
/// the speaker is not the one doubted (nobody is uncertain whether they themself are sure), and the clause says something.
pub fn doubtable(m: &Message) -> bool {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    let unfilled = roles.iter().any(|(r, id)| *r != Role::Time && matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Unknown))));
    !unfilled && !matches!(subject(m), Some(Ent::Speaker)) && worth_saying(m)
}

/// The one the clause is about: its agent, else its theme.
fn subject(m: &Message) -> Option<&Ent> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = [Role::Agent, Role::Theme].iter().find_map(|want| roles.iter().find(|(r, _)| r == want))?;
    match m.nodes.get(id.0 as usize) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    }
}

/// Not of a moment of time ("the day is busy") and not of a thing that is its own description ("the town is a town").
fn worth_saying(m: &Message) -> bool {
    use crate::mcl::legend::{get, Class};
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    let timed = matches!(subject(m), Some(Ent::Desc { concept, .. }) if get(*concept).is_some_and(|e| e.class == Class::Time));
    let described = |id: &NodeId| match m.nodes.get(id.0 as usize) {
        Some(Node::En(Ent::Desc { concept, .. })) => Some(*concept),
        _ => None,
    };
    let twice = roles.iter().enumerate().any(|(i, (_, a))| described(a).is_some_and(|c| roles[i + 1..].iter().any(|(_, b)| described(b) == Some(c))));
    !timed && !twice
}

/// A doing of one of the two who talk that is not over: "I don't know what I make." and "I don't know who you talk to." are
/// nothing a speaker says; of a deed done they may not know ("when you attacked me").
fn own_doing(m: &Message) -> bool {
    let past = matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((Tense::Past, _))));
    matches!(subject(m), Some(Ent::Speaker | Ent::Addressee)) && !past
}

/// "Welcome to Dunmere.": a greeting that names the place a newcomer has come to.
pub fn welcome(place: &str, register: Register) -> SpeechPlan {
    // a bare act has no content to hold a message: a greeting of a place carries one
    let mut plan = Say::new(Act::Greet, EConcept::Be).agent(Np::Dummy).register(register).plan();
    let message = Message { nodes: vec![Node::En(Ent::Name(0))], names: vec![place.to_string()], ..Say::bare(Act::Greet).message() };
    if let Some(c) = plan.utt.content.as_mut() {
        c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(message)) });
    }
    plan
}

/// A plan whose meaning is the message given.
fn carrying(say: Say, message: Message, register: Register) -> SpeechPlan {
    let mut plan = say.register(register).plan();
    if let Some(c) = plan.utt.content.as_mut() {
        c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(message)) });
    }
    plan
}

/// "Which item do you mean?": a bare question back has no content, so this one carries a message of the thing asked about,
/// and can be said again.
pub fn which_item(register: Register) -> SpeechPlan {
    which_of(EConcept::Thing, register)
}

/// "Which job do you mean?": the question back about one of a kind, carrying the kind asked about.
pub fn which_of(kind: EConcept, register: Register) -> SpeechPlan {
    let thing = Ent::Desc { concept: kind.mcl(), count: None, qualities: Vec::new(), of: None, given: true };
    let message = Message { nodes: vec![Node::En(thing)], names: Vec::new(), ..Say::bare(Act::Clarify).message() };
    carrying(Say::new(Act::Clarify, EConcept::Be).agent(Np::Dummy), message, register)
}

/// "I don't need the coins.": coins held out to one who is owed nothing.
pub fn coins_unwanted(register: Register) -> SpeechPlan {
    let say = Say::new(Act::Assert, EConcept::Need).agent(Np::Speaker).thing(Np::The(EConcept::Coin)).no();
    let mut message = say.clone().message();
    for node in &mut message.nodes {
        if let Node::En(Ent::Desc { concept, qualities, .. }) = node {
            if *concept == EConcept::Coin.mcl() {
                qualities.extend(crate::mcl::legend::concept("Plural"));
            }
        }
    }
    carrying(say, message, register)
}

/// The text the composer makes of a message, none when it has a gap for it.
fn said_text(m: &Message, register: Register) -> Option<String> {
    use crate::voice::{nobody, Style, Who};
    let sex = |_: &Ent| None;
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &nobody };
    super::super::constructions::say_in(m, &who, Style { contract: true }, register).ok().filter(|t| !t.trim().is_empty())
}

/// Whether the composer words the message whole: a message it has a gap for would be worded by the older realizer as
/// another sentence, so the speaker says the bare "I don't know." instead.
fn sayable(m: &Message, register: Register) -> bool {
    use crate::voice::{nobody, Style, Who};
    let sex = |_: &Ent| None;
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &nobody };
    super::super::constructions::say_in(m, &who, Style { contract: true }, register).is_ok_and(|t| !t.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::EConcept as C;

    fn text(s: Say) -> Option<String> {
        let plan = s.not_known()?;
        let m = plan.utt.content.as_ref()?.frame.as_ref()?.message.as_ref()?.clone();
        use crate::voice::{nobody, Style, Who};
        let sex = |_: &Ent| None;
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &nobody };
        super::super::super::constructions::say_in(&m, &who, Style { contract: true }, Register::Plain).ok()
    }

    #[test]
    fn an_asked_time_is_named_when_another_role_stays() {
        let ask = Say::new(Act::AskWh(Wh::When), C::Attack).agent(Np::Addressee).patient(Np::Speaker).time(Time::Earlier);
        assert_eq!(text(ask).as_deref(), Some("I don't know when you attacked me."));
    }

    #[test]
    fn a_yes_or_no_is_doubted_whole_or_stays_bare() {
        // a part the composer would drop leaves the bare "I don't know."
        let dangerous = Say::new(Act::AskIf, C::Be).agent(Np::Name("Yora".into())).quality(crate::marks::Quality::Dangerous);
        assert!(text(dangerous).is_none_or(|t| t.contains("Yora") && t.contains("dangerous")), "a part is never dropped");
        let boar = Say::new(Act::AskIf, C::Be).thing(Np::A(C::Boar));
        assert!(text(boar).is_none_or(|t| t.contains("boar")), "a part is never dropped");
    }

    #[test]
    fn a_question_that_asks_only_for_a_time_stays_bare() {
        assert_eq!(text(Say::new(Act::AskWh(Wh::When), C::Be)), None);
    }
}
