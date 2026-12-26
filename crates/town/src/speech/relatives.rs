//! Unnamed relatives belong to the pair who heard the disclosure. Their
//! identity is the speaker's description at a node of that line, never a resident.
use kernel::{GameTime, PersonId};
use lingua::bridge::Tongue;
use lingua::concepts::{from_mcl, Concept};
use lingua::marks::Register;
use lingua::mcl::{Act, Certainty, Ent, Message, Modality, Node, NodeId, Role, Source};
use lingua::mentions::{Kind, Mention};
use lingua::plan::{turn::{Open, Scope}, TurnReadings};
use lingua::say::Arg;
use lingua::speech_plan::Analysis;

type Pair = (PersonId, PersonId);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Relative {
    pub pair: Pair,
    pub line: u64,
    pub node: NodeId,
    pub kind: Concept,
    pub many: bool,
    pub at: GameTime,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Unrelated,
    Named { kind: Concept, node: NodeId, many: bool },
    Pronoun { sex: u8, node: NodeId },
}

fn sex(kind: Concept) -> Option<u8> {
    use Concept::*;
    match kind {
        Sister | Mother | Daughter | Wife => Some(1),
        Brother | Father | Son | Husband => Some(0),
        _ => None,
    }
}

/// A single direct move the port and the listener agree on. A quote, a
/// report, a condition or a person's actual name must never be rebound.
pub(super) fn input(turns: &TurnReadings, a: &Analysis, tongue: &dyn Tongue) -> Option<Input> {
    let [turn] = turns.turns.as_slice() else { return None };
    let [said] = turn.moves.as_slice() else { return None };
    let [reading] = a.readings.as_slice() else { return None };
    let m = &said.meaning;
    if turns.truncated || !turns.gaps.is_empty() || !a.unknown.is_empty() || turn.confidence < 50 || reading.confidence < 50
        || said.scope != Scope::Direct || m.source != Source::None || tongue.heard(reading).0 != *m {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if attrs.modality != Modality::None {
        return None;
    }
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    // Only an independent question with a stated non-relative subject displaces the prior topic.
    // Courtesies, repairs and underspecified follow-ups do not renew or erase the old cue.
    if matches!(m.act, Act::AskWh | Act::AskIf) {
        let open = m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Unknown)));
        let changes = roles.iter().any(|&(role, id)| matches!(role, Role::Theme | Role::Topic | Role::Goal)
            && matches!(node(id), Some(Node::En(Ent::Desc { concept, of: None, .. }))
                if from_mcl(*concept).is_some_and(|kind| sex(kind).is_none())));
        return (!open && changes).then_some(Input::Unrelated);
    }
    if m.act != Act::Assert || m.certainty != Certainty::Sure {
        return None;
    }
    let person_role = |role| matches!(role, Role::Agent | Role::Theme | Role::Patient);
    if let [slot] = said.slots.as_slice() {
        if slot.open != Open::Anaphor || slot.event != NodeId(0) || !person_role(slot.role) {
            return None;
        }
        let id = roles.iter().find(|(role, _)| *role == slot.role)?.1;
        if node(id) != Some(&Node::En(Ent::Unknown)) {
            return None;
        }
        let c = reading.utt.content.as_ref()?;
        let mut pronouns = [&c.agent, &c.patient, &c.thing].into_iter().filter_map(|arg| match arg {
            Arg::Third(n @ (0 | 1)) => Some(*n),
            _ => None,
        });
        let sex = pronouns.next()?;
        return pronouns.next().is_none().then_some(Input::Pronoun { sex, node: id });
    }
    if !said.slots.is_empty() || attrs.negative {
        return None;
    }
    let owned = *concept == Concept::Have.mcl() && roles.iter()
        .any(|&(role, id)| role == Role::Agent && node(id) == Some(&Node::En(Ent::Speaker)));
    let mut kin = roles.iter().filter_map(|&(role, id)| {
        let Node::En(Ent::Desc { concept, of, count, qualities, .. }) = node(id)? else { return None };
        let mine = of.is_some_and(|id| node(id) == Some(&Node::En(Ent::Speaker)))
            || (of.is_none() && owned && role == Role::Theme);
        if !mine || !person_role(role) || *count == Some(0) { return None; }
        let kind = from_mcl(*concept)?;
        sex(kind)?;
        let many = count.is_some_and(|n| n > 1)
            || qualities.iter().any(|q| lingua::mcl::legend::name_of(*q) == "Plural");
        Some(Input::Named { kind, node: id, many })
    });
    let relative = kin.next()?;
    kin.next().is_none().then_some(relative)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Unchanged,
    Bound,
    Which(Concept),
}

/// This runs after ordinary intake. The projected answer context stays out
/// of the speaker's facts and is not stored as an independently heard line.
pub(super) fn accept(rows: &mut Vec<Relative>, pair: Pair, line: u64, now: GameTime,
    input: Option<Input>, known: &[Mention], a: &mut Analysis, tongue: &dyn Tongue) -> Outcome {
    rows.retain(|r| now.since(r.at) <= 5 * GameTime::MINUTE);
    match input {
        None => return Outcome::Unchanged,
        Some(Input::Unrelated) => rows.retain(|r| r.pair != pair),
        Some(Input::Named { kind, node, many }) => {
            if rows.iter().any(|r| r.pair == pair && r.line == line) {
                return Outcome::Unchanged;
            }
            if rows.len() == 8 { rows.remove(0); }
            rows.push(Relative { pair, line, node, kind, many, at: now });
        }
        Some(Input::Pronoun { sex: want, node }) => {
            // A competing named person stays with the ordinary reference reader.
            if known.iter().any(|m| m.kind == Kind::Person && m.ago <= 2 && (m.name.is_some() || m.id.is_some())) {
                return Outcome::Unchanged;
            }
            let mut matching = rows.iter().filter(|r| r.pair == pair && sex(r.kind) == Some(want));
            let Some(first) = matching.next().copied() else { return Outcome::Unchanged };
            let mut many = first.many;
            for other in matching {
                if other.kind != first.kind { return Outcome::Unchanged; }
                many = true;
            }
            if many { return Outcome::Which(first.kind); }
            if bind(a, tongue, node, first.kind).is_some() {
                rows.retain(|r| r.pair != pair);
                rows.push(Relative { at: now, ..first });
                return Outcome::Bound;
            }
        }
    }
    Outcome::Unchanged
}

/// Fill only the open node and preserve every other role, including negation.
fn bind(a: &mut Analysis, tongue: &dyn Tongue, node: NodeId, kind: Concept) -> Option<()> {
    let [reading] = a.readings.as_slice() else { return None };
    let mut m: Message = tongue.heard(reading).0;
    let owner = match m.nodes.iter().position(|n| *n == Node::En(Ent::Speaker)) {
        Some(i) => NodeId(i.try_into().ok()?),
        None => {
            let id = NodeId(m.nodes.len().try_into().ok()?);
            m.nodes.push(Node::En(Ent::Speaker));
            id
        }
    };
    let slot = m.nodes.get_mut(usize::from(node.0))?;
    if *slot != Node::En(Ent::Unknown) { return None; }
    *slot = Node::En(Ent::Desc { concept: kind.mcl(), count: None, qualities: Vec::new(), of: Some(owner), given: true });
    m.validate().ok()?;
    let mut bound = reading.clone();
    bound.utt = tongue.plan_of(&m, Register::Plain)?.utt;
    if tongue.heard(&bound).0 != m { return None; }
    let old = reading.utt.clone();
    for r in a.readings.iter_mut().chain(&mut a.sentences)
        .chain(a.seq.messages.iter_mut().filter_map(|m| m.reading.as_mut())) {
        if r.utt == old { r.utt = bound.utt.clone(); }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::speech_plan::LanguageContext;

    const PAIR: Pair = (PersonId(42), PersonId(11));

    fn step(rows: &mut Vec<Relative>, pair: Pair, line: u64, now: u64, text: &str) -> (Outcome, Option<Message>) {
        let t = lingua::tongues::english();
        let mut a = t.analyze(text, &LanguageContext::everything());
        let turns = t.read_turn(text, &Default::default());
        let parsed = input(&turns, &a, t);
        let result = accept(rows, pair, line, GameTime(now), parsed, &[], &mut a, t);
        if result == Outcome::Bound {
            assert_eq!(a.sentences[0].utt, a.readings[0].utt);
            assert_eq!(a.seq.messages[0].reading.as_ref().unwrap().utt, a.readings[0].utt);
        }
        (result, a.readings.first().map(|r| t.heard(r).0))
    }

    #[test]
    fn relative_reference_is_local() {
        for (disclosure, follow, kind) in [
            ("My father died yesterday.", "I miss him.", Concept::Father),
            ("My brother died yesterday.", "I miss him.", Concept::Brother),
            ("My sister died.", "She was kind.", Concept::Sister),
            ("I'm worried about my sister.", "I miss her.", Concept::Sister),
        ] {
            let mut rows = Vec::new();
            step(&mut rows, PAIR, 1, 0, disclosure);
            let (outcome, msg) = step(&mut rows, PAIR, 2, 60, follow);
            assert_eq!(outcome, Outcome::Bound, "{disclosure} {follow}");
            let m = msg.unwrap();
            assert!(m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, of: Some(owner), .. })
                if *concept == kind.mcl() && m.nodes[usize::from(owner.0)] == Node::En(Ent::Speaker))));
            assert!(!m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(_) | Ent::Unknown))));
            assert_eq!(rows[0].line, 1);
        }
    }

    #[test]
    fn relative_reference_is_local_to_a_clear_direct_turn_and_a_single_candidate() {
        let mut rows = Vec::new();
        assert_eq!(step(&mut rows, PAIR, 1, 0, "I miss her.").0, Outcome::Unchanged);
        step(&mut rows, PAIR, 2, 1, "My sister died.");
        step(&mut rows, PAIR, 2, 1, "My sister died.");
        assert_eq!(rows.len(), 1);
        for pair in [(PAIR.1, PAIR.0), (PAIR.0, PersonId(1))] {
            assert_eq!(step(&mut rows, pair, 3, 2, "I miss her.").0, Outcome::Unchanged);
        }
        for line in ["I miss him.", "\"I miss her.\"", "He said she was kind.", "If she died, I would stay."] {
            assert_eq!(step(&mut rows.clone(), PAIR, 4, 3, line).0, Outcome::Unchanged, "{line}");
        }
        let mut two = rows.clone();
        step(&mut two, PAIR, 5, 4, "My sister is ill.");
        assert_eq!(step(&mut two, PAIR, 6, 5, "I miss her.").0, Outcome::Which(Concept::Sister));
        let mut mixed = rows.clone();
        step(&mut mixed, PAIR, 7, 6, "My mother died.");
        assert_eq!(step(&mut mixed, PAIR, 8, 7, "I miss her.").0, Outcome::Unchanged);
        let mut changed = rows.clone();
        step(&mut changed, PAIR, 9, 8, "Where is the inn?");
        assert_eq!(step(&mut changed, PAIR, 10, 9, "I miss her.").0, Outcome::Unchanged);
        assert_eq!(step(&mut rows, PAIR, 11, 400, "I miss her.").0, Outcome::Unchanged);
    }

    #[test]
    fn relative_reference_survives_asides_until_a_topic_switch_or_expiry() {
        let mut rows = Vec::new();
        step(&mut rows, PAIR, 1, 0, "My sister died.");
        let other = (PAIR.0, PersonId(8));
        step(&mut rows, other, 2, 1, "Where is the inn?");
        assert_eq!(step(&mut rows, other, 3, 2, "I miss her.").0, Outcome::Unchanged);
        for aside in ["Hello.", "Thank you.", "Yes.", "I see.", "What?", "Blorple snid.", "Is she well?"] {
            let mut kept = rows.clone();
            step(&mut kept, PAIR, 4, 20, aside);
            assert_eq!(kept, rows, "{aside}");
            assert_eq!(step(&mut kept, PAIR, 5, 30, "I miss her.").0, Outcome::Bound, "{aside}");
        }
        let t = lingua::tongues::english();
        let text = "Where is the inn?";
        let mut a = t.analyze(text, &LanguageContext::everything());
        a.readings[0].confidence = 10;
        assert!(input(&t.read_turn(text, &Default::default()), &a, t).is_none());
        for changes in ["Where is the inn?", "Do you have bread?"] {
            let mut cleared = rows.clone();
            step(&mut cleared, PAIR, 6, 40, changes);
            assert!(cleared.is_empty(), "{changes}");
            assert_eq!(step(&mut cleared, PAIR, 7, 45, "I miss her.").0, Outcome::Unchanged);
        }
        step(&mut rows, PAIR, 8, 290, "Thank you.");
        assert_eq!(step(&mut rows, PAIR, 9, 301, "I miss her.").0, Outcome::Unchanged);
    }
}
