//! What is said of a question that no record answers as it was asked, from the candidates of the one query, best first: another
//! record that answers whole, a record that leaves out a restriction of the question (the part it says nothing of is owned up
//! to), the no of a set that is held whole, and a true thing of the same subject that lacks the very part asked for.
use super::*;

/// The sentences found, each with what it rests on.
pub(crate) struct Near {
    pub plans: Vec<(SpeechPlan, Basis)>,
    /// Whether they answer; else they only lie near, and the caller first says what is not known.
    pub answers: bool,
    /// Whether the first sentence leaves out a restriction of the question, so that it is not to be said without the next.
    pub partial: bool,
}

/// The nearest the one asked can say. `fits` judges a sentence that is to answer: whether it covers the question.
pub(crate) fn near(q: &Query, question: &Message, reg: Register, fits: &dyn Fn(&SpeechPlan) -> bool) -> Option<Near> {
    let question = &ever(question);
    let keep = held::keeps(q, question, false);
    // A record said under a no ("No. Alta Garr is a smith.") is worded by `answer_from` alone.
    let found: Vec<Cand> = candidates(q, question).into_iter().filter(|c| c.found.message.act != MAct::Correct && keep(&c.found)).collect();
    let said = |c: &Cand| said_unasked(q, &c.found, reg).map(|plan| (plan, c.found.basis));
    for c in found.iter().filter(|c| c.cover.asked) {
        let Some((plan, basis)) = said(c).filter(|(plan, _)| fits(plan)) else { continue };
        let open = c.cover.dropped.iter().find_map(|role| not_known_of(q, question, *role, reg)).map(|plan| (plan, Basis::Inferred("nothing-held")));
        return Some(Near { partial: open.is_some(), plans: std::iter::once((plan, basis)).chain(open).collect(), answers: true });
    }
    if let Some(denied) = complete::object_denied(q, question) {
        let plans: Vec<_> = denied.iter().filter_map(|f| said_unasked(q, f, reg).map(|plan| (plan, f.basis))).collect();
        if plans.len() == denied.len() {
            return Some(Near { plans, answers: true, partial: false });
        }
    }
    if let Some(plan) = not_remembered(q, question).and_then(|f| said_unasked(q, &f, reg)) {
        return Some(Near { plans: vec![(plan, Basis::SelfModel)], answers: true, partial: false });
    }
    let beside = found.iter().filter(|c| !c.cover.asked && says_more(question, &c.found.message)).find_map(said)?;
    Some(Near { plans: vec![beside], answers: false, partial: false })
}

/// "I think I didn't fight at the inn.": one remembers what one did, so a deed of one's own that no record and no belief gives, whole
/// or in part, was not done as far as one remembers. Never of a wrong, held or kept back (`held::answer` denies or refuses it), and
/// never of a state.
fn not_remembered(q: &Query, question: &Message) -> Option<Found> {
    let (concept, roles, attrs) = event(question)?;
    let mine = roles.iter().any(|(r, id)| *r == Role::Agent && node(question, *id) == Some(&Node::En(Ent::Addressee)));
    let mut deed = world::Gist::new(lingua::mcl::legend::name_of(concept));
    deed.patient = world::Who::Someone;
    if question.act != MAct::AskIf || !mine || attrs.negative || attrs.modality != Modality::None || tense(attrs) != Tense::Past
        || lingua::mcl::implied::is_state(concept) || world::About::wrong(&deed) {
        return None;
    }
    let same = |m: &Message| event(m).is_some_and(|(c, _, _)| semantic::event_agrees(concept, c));
    if candidates(q, question).iter().any(|c| same(&c.found.message)) || held::kept_back(q, question) {
        return None;
    }
    let mut message = crate::memory::bound(question, q.asker, q.me)?;
    message.act = MAct::Assert;
    message.certainty = MCertainty::Think;
    if let Some(Node::Ev { attrs, .. }) = message.nodes.first_mut() {
        attrs.negative = true;
    }
    Some(Found { message, basis: Basis::SelfModel, certainty: Certainty::Think })
}

/// Whether the record fills a role the question does not name: what the question itself gives is not said back to it.
fn says_more(question: &Message, record: &Message) -> bool {
    let (Some((_, asked, _)), Some((_, held, _))) = (event(question), event(record)) else { return false };
    held.iter().any(|(role, _)| *role != Role::Time && !asked.iter().any(|(r, _)| r == role))
}

/// "I can't say about farmers.": the part of the question the record says nothing of. None for a part with no name of its own
/// ("here"), for one that is a clause, and for the day of the talk, which a doing said of the present holds for as well.
fn not_known_of(q: &Query, question: &Message, role: Role, reg: Register) -> Option<SpeechPlan> {
    let (_, roles, _) = event(question)?;
    let Node::En(what) = node(question, roles.iter().find(|(r, _)| *r == role)?.1)? else { return None };
    let what = match what {
        Ent::Unknown | Ent::Asked | Ent::Desc { of: Some(_), .. } => return None,
        Ent::Desc { concept, .. } if role == Role::Time && *concept == Concept::Today.mcl() => return None,
        Ent::Speaker => Ent::Addressee,
        Ent::Addressee => Ent::Speaker,
        // People of a kind, whoever they are: "farmers", also where the question reached here without its plural.
        Ent::Desc { concept, count: None, qualities, of: None, given: false }
            if qualities.is_empty() && lingua::mcl::legend::get(*concept).is_some_and(|e| matches!(e.class, lingua::mcl::legend::Class::Person | lingua::mcl::legend::Class::Trade)) =>
            Ent::Desc { concept: *concept, count: None, qualities: vec![lingua::mcl::legend::concept("Plural")?], of: None, given: false },
        other => other.clone(),
    };
    let attrs = lingua::mcl::Attrs { modality: Modality::Can, negative: true, ..lingua::mcl::Attrs::NONE };
    let nodes = vec![
        Node::Ev { concept: Concept::Say.mcl(), roles: vec![(Role::Agent, NodeId(1)), (Role::Topic, NodeId(2))], attrs },
        Node::En(Ent::Speaker),
        Node::En(what),
    ];
    let mut m = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: MCertainty::Sure, nodes, ..question.clone() };
    held::named(q, &mut m);
    let m = m.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

#[cfg(test)]
mod tests;
