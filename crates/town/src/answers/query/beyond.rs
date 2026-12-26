//! What is held of what lies beyond the town: whether a question asks it, and the beliefs of the canon that answer.
use super::*;

/// Whether the question is about a kind or an entry of the canon: the message holds a kind, an entry, or a description of a
/// concept some entry of this world has ("the king", "the sea").
pub(crate) fn canon_asked(g: &Ground, m: &Message) -> bool {
    // "Tell me a story." asks for what is told
    let told = m.act == MAct::Request && event(m).is_some_and(|(c, roles, _)| lingua::mcl::legend::name_of(c) == "Tell"
        && roles.iter().any(|(r, id)| *r == Role::Agent && matches!(node(m, *id), Some(Node::En(Ent::Addressee)))));
    // "this town" is the one they stand in, told by the place answers, not a tale
    // what is told of it or asked of how it is: the town is the topic of the telling, or what the question is about
    let here = event(m).is_some_and(|(c, roles, _)| {
        let about = if told { Role::Topic } else { Role::Theme };
        (told || lingua::mcl::legend::name_of(c) == "Be") && roles.iter().any(|(r, id)| *r == about
            && matches!(node(m, *id), Some(Node::En(Ent::Desc { concept, given: true, .. })) if *concept == lingua::concepts::Concept::Town.mcl()))
    });
    if here {
        return false;
    }
    if told {
        return true;
    }
    if !matches!(m.act, MAct::AskWh | MAct::AskIf) {
        return false;
    }
    let canon = &g.sim.world().canon;
    m.nodes.iter().any(|n| match n {
        Node::En(Ent::Kind(_) | Ent::Canon(_)) => true,
        Node::En(Ent::Desc { concept, .. }) => !canon.by_concept(lingua::mcl::legend::name_of(*concept)).is_empty(),
        _ => false,
    })
}

/// The entry of the canon a belief is about: the one it names, or else the first of the kind it speaks of.
pub(super) fn entry_of(q: &Query, m: &Message) -> Option<u32> {
    let canon = &q.g.sim.world().canon;
    m.nodes.iter().find_map(|n| match n {
        Node::En(Ent::Canon(id)) => Some(*id),
        Node::En(Ent::Kind(k)) => canon.by_concept(lingua::mcl::legend::name_of(*k)).first().map(|e| e.id.0),
        _ => None,
    })
}

/// How sure a belief of the canon is said: a tale, an opinion or hearsay only is `Heard`; else by the confidence.
pub(crate) fn certainty_of(held: &know::Held) -> Certainty {
    let message = held.claim.message();
    if message.source == MSource::Legend || held.evidence == world::Evidence::Opinion {
        Certainty::Heard
    } else if held.confidence.0 >= kernel::Unit::from_percent(80).0 {
        Certainty::Sure
    } else if held.confidence.0 >= kernel::Unit::from_percent(50).0 {
        Certainty::Think
    } else {
        Certainty::Guess
    }
}

/// The legend concepts a message names by its kinds and entries; with `roles` only those of the roles agent, theme and topic
/// of its event (what a belief is about), else every description of a concept some entry of this world has (what a question asks
/// after).
pub(super) fn concepts_named(q: &Query, m: &Message, roles: bool) -> Vec<&'static str> {
    let canon = &q.g.sim.world().canon;
    let name = |ent: &Ent| -> Option<&'static str> {
        match ent {
            Ent::Kind(k) => Some(lingua::mcl::legend::name_of(*k)),
            Ent::Canon(id) => canon.entry(world::canon::CanonId(*id)).map(|e| e.concept),
            Ent::Desc { concept, .. } => Some(lingua::mcl::legend::name_of(*concept)).filter(|n| !canon.by_concept(n).is_empty()),
            _ => None,
        }
    };
    let ids: Vec<NodeId> = match (roles, event(m)) {
        (true, Some((_, rs, _))) => rs.iter().filter(|(r, _)| matches!(r, Role::Agent | Role::Theme | Role::Topic)).map(|(_, id)| *id).collect(),
        (true, None) => Vec::new(),
        (false, _) => (0..m.nodes.len()).map(|i| NodeId(i as u8)).collect(),
    };
    ids.into_iter().filter_map(|id| match node(m, id) { Some(Node::En(e)) => name(e), _ => None }).collect()
}

/// The entry that is the agent of the belief, when the agent is an entry of the canon.
pub(super) fn agent_entry(m: &Message) -> Option<u32> {
    let (_, roles, _) = event(m)?;
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Agent)?;
    match node(m, *id) {
        Some(Node::En(Ent::Canon(c))) => Some(*c),
        _ => None,
    }
}

/// Whom an entry is a forebear of, when the canon says so.
pub(super) fn forebear_of(q: &Query, entry: u32) -> Option<PersonId> {
    q.g.sim.world().canon.facts_of(world::canon::Subject::Canon(world::canon::CanonId(entry))).find_map(|f| match f.rel {
        world::canon::Rel::KinOf { who, .. } => Some(who),
        _ => None,
    })
}

/// Whether the one asked is among those the canon gives the entry as a forebear of.
pub(super) fn forebear_of_me(q: &Query, entry: u32) -> bool {
    q.g.sim.world().canon.facts_of(world::canon::Subject::Canon(world::canon::CanonId(entry)))
        .any(|f| matches!(f.rel, world::canon::Rel::KinOf { who, .. } if who == q.me))
}

/// A belief of the canon as an answer; none when it names no entry.
pub(crate) fn canon_found(q: &Query, h: &know::Held) -> Option<Found> {
    let m = h.claim.message();
    let id = entry_of(q, m)?;
    Some(Found { message: m.clone(), basis: Basis::Canon(id), certainty: certainty_of(h) })
}

/// The order of the loose pass: what one saw of one's own line, another sight, where it lives, what it is, that it is.
pub(super) fn event_rank(q: &Query, m: &Message) -> u8 {
    let Some((concept, _, _)) = event(m) else { return 9 };
    match lingua::mcl::legend::name_of(concept) {
        "See" => if agent_entry(m).is_some_and(|e| forebear_of_me(q, e)) { 0 } else { 1 },
        "Live" => 2,
        "Be" => 3,
        "Exist" => 4,
        _ => 5,
    }
}

/// Source (2): what the one asked believes of what lies beyond the town (`Claim::beyond`), through the message of the claim.
/// How sure it is said follows the confidence of the belief; a tale of the canon is said as a tale, never as a fact.
/// When no belief matches the question role for role, a second pass takes the beliefs that are about the same kind or entry
/// ("Have you heard of dragons?" has no belief of the event Hear), in the order of `event_rank`, then certainty, then text.
pub(super) fn believed(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let before = found.len();
    for held in crate::answers::hush::held_of(&q.g.soc.minds, q.me).filter(|h| h.claim.beyond()) {
        if !matches(q, question, held.claim.message()) {
            continue;
        }
        let Some(f) = canon_found(q, held) else { continue };
        push(found, CANON, f);
    }
    if found.len() > before {
        return;
    }
    // Who did a thing, how long or why, is not answered by another belief about the same kind.
    if matches!(asked_role(question), Some(Role::Agent | Role::Amount | Role::Cause)) {
        return;
    }
    let wanted = concepts_named(q, question, false);
    if wanted.is_empty() {
        return;
    }
    for held in crate::answers::hush::held_of(&q.g.soc.minds, q.me).filter(|h| h.claim.beyond()) {
        let message = held.claim.message();
        let about = concepts_named(q, message, true);
        if !about.iter().any(|c| wanted.contains(c)) {
            continue;
        }
        let Some(f) = canon_found(q, held) else { continue };
        let key = event_rank(q, message) * 8 + rank(f.certainty);
        push_ranked(found, key, CANON, f, Coverage::whole());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_legend_of_this_town_is_a_tale_and_the_town_itself_is_not() {
        let f = crate::graph_view::fixture::fx();
        let tell = |topic: &str| Message::parse(&format!("mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:now | n1 En addressee | n2 En speaker | n3 {topic}")).expect("a message");
        assert!(canon_asked(&f.ground(), &tell("En D Legend")));
        assert!(!canon_asked(&f.ground(), &tell("En D Town given")));
    }
}
