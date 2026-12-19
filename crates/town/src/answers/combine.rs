//! Multi-hop concept recall and joined answers from `know::Minds` and `lingua::mcl::dict` (stage 9, 9S2).
use super::Said;
use crate::concepts;
use crate::reply::{direct, own_things};
use crate::speech::Ground;
use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::context::{Context, RefKind};
use know::recall::EpistemicStatus;
use know::Held;
use lingua::english::say::{Np, Say};
use lingua::english::speech::{heard as reading_to_mcl, plan_of_message};
use lingua::english::{Act, Arg, Certainty, Concept as EngConcept, Det, Reading, Register, SpeechPlan, Wh};
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{self, Attrs, Ent, Message, Node, NodeId, Op, Role, Source};
use std::cmp::Reverse;
use world::{PlaceKind, Site};

fn eng_of_mcl(c: mcl::Concept) -> Option<EngConcept> {
    lingua::concepts::from_mcl(c)
}

fn is_mass_concept(c: EngConcept) -> bool {
    matches!(
        c,
        EngConcept::Bread
            | EngConcept::Food
            | EngConcept::Wood
            | EngConcept::Work
            | EngConcept::Help
            | EngConcept::Water
            | EngConcept::Salt
            | EngConcept::Milk
            | EngConcept::Wheat
            | EngConcept::Meat
            | EngConcept::Iron
            | EngConcept::Clay
            | EngConcept::Cloth
            | EngConcept::Paper
            | EngConcept::Grain
            | EngConcept::Flour
            | EngConcept::Fish
    )
}

fn np_for_good(c: EngConcept, given: bool) -> Np {
    if given {
        Np::The(c)
    } else if is_mass_concept(c) {
        Np::Bare(c)
    } else {
        Np::A(c)
    }
}

fn mcl_certainty(c: Certainty) -> mcl::Certainty {
    match c {
        Certainty::Sure => mcl::Certainty::Sure,
        Certainty::Think => mcl::Certainty::Think,
        Certainty::Guess => mcl::Certainty::Guess,
        Certainty::Heard => mcl::Certainty::Heard,
        Certainty::DontKnow => mcl::Certainty::DontKnow,
    }
}

fn certainty_of_recalled(status: EpistemicStatus, conf: Unit) -> Certainty {
    match status {
        EpistemicStatus::Contested => Certainty::Guess,
        EpistemicStatus::Supported if conf >= Unit::from_percent(75) => Certainty::Sure,
        _ if conf >= Unit::from_percent(50) => Certainty::Think,
        _ => Certainty::Guess,
    }
}

fn certainty_of_self_told(asker: PersonId, h: &Held) -> Certainty {
    if h.teller == Some(asker) {
        if h.confidence >= Unit::from_percent(55) {
            Certainty::Sure
        } else if h.confidence >= Unit::from_percent(35) {
            Certainty::Think
        } else {
            Certainty::Guess
        }
    } else if h.confidence >= Unit::from_percent(75) {
        Certainty::Sure
    } else if h.confidence >= Unit::from_percent(50) {
        Certainty::Think
    } else {
        Certainty::Guess
    }
}

fn role_node<'a>(m: &'a Message, roles: &[(Role, NodeId)], want: Role) -> Option<&'a Node> {
    let id = roles.iter().find(|(r, _)| *r == want)?.1;
    m.nodes.get(usize::from(id.0))
}

fn unwrap_question_event(m: &Message) -> Option<(mcl::Concept, &[(Role, NodeId)], &Attrs)> {
    let mut cur = NodeId(0);
    for _ in 0..4 {
        match m.nodes.get(usize::from(cur.0))? {
            Node::Op { op: Op::Knows | Op::Believes | Op::Says, args } if args.len() == 2 => {
                cur = args[1];
            }
            Node::Ev { concept, roles, attrs } => {
                let name = legend::name_of(*concept);
                if matches!(name, "Remember" | "Know")
                    && matches!(role_node(m, roles, Role::Agent), Some(Node::En(Ent::Addressee)))
                {
                    if let Some((_, inner)) = roles
                        .iter()
                        .find(|(r, id)| {
                            matches!(r, Role::Topic | Role::Theme)
                                && matches!(m.nodes.get(usize::from(id.0)), Some(Node::Ev { .. }))
                        })
                    {
                        cur = *inner;
                        continue;
                    }
                }
                return Some((*concept, roles.as_slice(), attrs));
            }
            _ => return None,
        }
    }
    None
}

fn public_place(k: PlaceKind) -> bool {
    matches!(
        k,
        PlaceKind::Tavern | PlaceKind::Store | PlaceKind::Well | PlaceKind::Square | PlaceKind::Shrine
    )
}

fn known_places_of(me: PersonId, g: &Ground) -> Vec<PlaceId> {
    let world = g.sim.world();
    let mut known: Vec<PlaceId> = Vec::new();
    if let Some(p) = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place) {
        known.push(p);
    }
    if me.index() < g.sim.bodies().len() {
        known.extend(world.places.iter().filter(|p| public_place(p.kind)).map(|p| p.id));
        if let Some(p) = world.people.get(me.index()) {
            known.push(p.home);
            known.push(p.work);
        }
        for p in &world.people {
            if p.id != me && g.soc.minds.relation(me, p.id).familiarity > 0 {
                known.push(p.home);
                known.push(p.work);
            }
        }
    }
    for h in g.soc.minds.held_of(me) {
        match h.claim.gist().place {
            Site::At(pid) | Site::Near(pid) => known.push(pid),
            _ => {}
        }
        for n in &h.claim.message().nodes {
            if let Node::En(Ent::Place(pid)) = n {
                known.push(PlaceId(*pid));
            }
        }
    }
    known.sort();
    known.dedup();
    known
}

fn held_workplace_of(me: PersonId, who: PersonId, g: &Ground) -> Option<PlaceId> {
    let mut best: Option<(u16, PlaceId)> = None;
    for h in g.soc.minds.held_of(me) {
        let m = h.claim.message();
        let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { continue };
        if attrs.negative {
            continue;
        }
        let name = legend::name_of(*concept);
        if !matches!(name, "Labour" | "Be" | "Sell") {
            continue;
        }
        let subject_role = if name == "Be" { Role::Theme } else { Role::Agent };
        if !matches!(role_node(m, roles, subject_role), Some(Node::En(Ent::Person(id))) if *id == who.0) {
            continue;
        }
        let Some(Node::En(Ent::Place(pid))) = role_node(m, roles, Role::Place) else { continue };
        let cand = (h.confidence.0, PlaceId(*pid));
        if best.is_none_or(|b| cand.0 > b.0 || (cand.0 == b.0 && cand.1 < b.1)) {
            best = Some(cand);
        }
    }
    best.map(|(_, pid)| pid)
}

/// What a `Like` is of: its theme, or its patient (the legend allows both, and the reader takes either: "I like apples").
fn liked<'m>(m: &'m Message, roles: &[(Role, NodeId)]) -> Option<&'m Node> {
    role_node(m, roles, Role::Theme).or_else(|| role_node(m, roles, Role::Patient))
}

fn best_held_for_asker<'a>(
    me: PersonId,
    asker: PersonId,
    g: &'a Ground,
    mut ok: impl FnMut(&Message, mcl::Concept, &[(Role, NodeId)], &Attrs) -> bool,
) -> Option<&'a Held> {
    g.soc
        .minds
        .held_of(me)
        .iter()
        .filter(|h| {
            let m = h.claim.message();
            let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
            ok(m, *concept, roles, attrs)
        })
        .max_by_key(|h| (h.teller == Some(asker), h.acquired.0, h.confidence.0))
}

fn reply_told_about_asker(
    me: PersonId,
    asker: PersonId,
    reading: &Reading,
    q_msg: &Message,
    ev_concept: mcl::Concept,
    ev_roles: &[(Role, NodeId)],
    g: &Ground,
    reg: Register,
) -> Option<SpeechPlan> {
    let ev_name = legend::name_of(ev_concept);
    let out_reg = direct(reg);
    let is_wh = q_msg.act == mcl::Act::AskWh || matches!(reading.utt.act, Act::AskWh(_));
    let is_if = q_msg.act == mcl::Act::AskIf || reading.utt.act == Act::AskIf;

    // 1. Trade recall: "Do you remember what I do?", "What do I do?", "What is my trade/job?"
    let asks_trade = is_wh
        && ((ev_name == "Do"
            && matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Speaker)))
            && matches!(role_node(q_msg, ev_roles, Role::Theme), Some(Node::En(Ent::Asked))))
            || (ev_name == "Be"
                && matches!(role_node(q_msg, ev_roles, Role::Theme), Some(Node::En(Ent::Speaker)))
                && matches!(
                    role_node(q_msg, ev_roles, Role::Quality).or_else(|| role_node(q_msg, ev_roles, Role::Theme)),
                    Some(Node::En(Ent::Asked))
                ))
            || reading.utt.content.as_ref().is_some_and(|c| {
                c.pred == EngConcept::Be
                    && c.owner == Arg::Speaker
                    && c.thing == Arg::Asked
                    && matches!(c.agent, Arg::Thing { concept: EngConcept::Job | EngConcept::Work, .. })
            }));
    if asks_trade {
        let held = best_held_for_asker(me, asker, g, |m, c, roles, attrs| {
            if attrs.negative || legend::name_of(c) != "Be" {
                return false;
            }
            let subj_ok = matches!(
                role_node(m, roles, Role::Theme).or_else(|| role_node(m, roles, Role::Agent)),
                Some(Node::En(Ent::Person(id))) if *id == asker.0
            );
            let trade_ok = roles.iter().any(|(r, id)| {
                matches!(r, Role::Quality | Role::Theme)
                    && matches!(
                        m.nodes.get(usize::from(id.0)),
                        Some(Node::En(Ent::Desc { concept: tc, .. }))
                            if legend::get(*tc).is_some_and(|e| e.class == Class::Trade)
                    )
            });
            subj_ok && trade_ok
        })?;
        let m = held.claim.message();
        let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
        let tc = roles.iter().find_map(|(r, id)| match (r, m.nodes.get(usize::from(id.0))) {
            (Role::Quality | Role::Theme, Some(Node::En(Ent::Desc { concept, .. })))
                if legend::get(*concept).is_some_and(|e| e.class == Class::Trade) =>
            {
                Some(*concept)
            }
            _ => None,
        })?;
        let cert = certainty_of_self_told(asker, held);
        if let Some(eng_tc) = eng_of_mcl(tc) {
            return Some(
                Say::new(Act::Assert, EngConcept::Be)
                    .agent(Np::Addressee)
                    .thing(Np::A(eng_tc))
                    .certainty(cert)
                    .register(out_reg)
                    .said(),
            );
        }
        let ans = Message {
            act: mcl::Act::Assert,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl_certainty(cert),
            source: Source::None,
            nodes: vec![
                Node::Ev {
                    concept: legend::concept("Be")?,
                    roles: vec![(Role::Theme, NodeId(1)), (Role::Quality, NodeId(2))],
                    attrs: Attrs::NONE,
                },
                Node::En(Ent::Addressee),
                Node::En(Ent::Desc { concept: tc, count: None, qualities: Vec::new(), of: None, given: false }),
            ],
            names: Vec::new(),
        }
        .canonical();
        return plan_of_message(&ans, out_reg);
    }

    // 2. Need recall: "What do I need?", "Do you remember what I need?"
    let asks_need = is_wh
        && ev_name == "Need"
        && matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Speaker)))
        && matches!(role_node(q_msg, ev_roles, Role::Theme), Some(Node::En(Ent::Asked)));
    if asks_need {
        let held = best_held_for_asker(me, asker, g, |m, c, roles, attrs| {
            !attrs.negative
                && legend::name_of(c) == "Need"
                && matches!(role_node(m, roles, Role::Agent), Some(Node::En(Ent::Person(id))) if *id == asker.0)
                && matches!(role_node(m, roles, Role::Theme), Some(Node::En(Ent::Desc { .. })))
        })?;
        let m = held.claim.message();
        let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
        let Some(Node::En(Ent::Desc { concept: nc, count, qualities, given, .. })) = role_node(m, roles, Role::Theme)
        else {
            return None;
        };
        let cert = certainty_of_self_told(asker, held);
        if qualities.is_empty() {
            if let Some(eng_nc) = eng_of_mcl(*nc) {
                let mut say = Say::new(Act::Assert, EngConcept::Need)
                    .agent(Np::Addressee)
                    .thing(np_for_good(eng_nc, *given))
                    .certainty(cert)
                    .register(out_reg);
                if let Some(n) = count.filter(|&n| n > 1) {
                    say = say.qty(u32::from(n));
                }
                return Some(say.said());
            }
        }
        let ans = Message {
            act: mcl::Act::Assert,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl_certainty(cert),
            source: Source::None,
            nodes: vec![
                Node::Ev {
                    concept: legend::concept("Need")?,
                    roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))],
                    attrs: Attrs::NONE,
                },
                Node::En(Ent::Addressee),
                Node::En(Ent::Desc {
                    concept: *nc,
                    count: *count,
                    qualities: qualities.clone(),
                    of: None,
                    given: *given,
                }),
            ],
            names: Vec::new(),
        }
        .canonical();
        return plan_of_message(&ans, out_reg);
    }

    // 3. Origin recall: "Where do I come from?", "Where am I from?"
    let asks_origin = is_wh
        && ((matches!(ev_name, "Come" | "Live")
            && matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Speaker)))
            && (ev_roles.iter().any(|(r, id)| {
                matches!(r, Role::Source | Role::Place | Role::Goal)
                    && matches!(q_msg.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Asked)))
            }) || reading.utt.act == Act::AskWh(Wh::Where)))
            || (ev_name == "Be"
                && matches!(role_node(q_msg, ev_roles, Role::Theme), Some(Node::En(Ent::Speaker)))
                && matches!(role_node(q_msg, ev_roles, Role::Source), Some(Node::En(Ent::Asked)))));
    if asks_origin {
        let held = best_held_for_asker(me, asker, g, |m, c, roles, attrs| {
            !attrs.negative
                && matches!(legend::name_of(c), "Come" | "Live")
                && matches!(role_node(m, roles, Role::Agent), Some(Node::En(Ent::Person(id))) if *id == asker.0)
                && [Role::Source, Role::Place, Role::Goal].into_iter().any(|r| {
                    matches!(
                        role_node(m, roles, r),
                        Some(Node::En(Ent::Place(_) | Ent::Desc { .. }))
                    )
                })
        })?;
        let m = held.claim.message();
        let Node::Ev { concept: hc, roles, .. } = m.nodes.first()? else { return None };
        let cert = certainty_of_self_told(asker, held);
        let origin_node = [Role::Source, Role::Place, Role::Goal]
            .into_iter()
            .find_map(|r| role_node(m, roles, r).filter(|n| !matches!(n, Node::En(Ent::Unknown))))?;
        match origin_node {
            Node::En(Ent::Place(pid)) => {
                let place_name = g.sim.world().places.get(*pid as usize)?.name.clone();
                if legend::name_of(*hc) == "Live" {
                    return Some(
                        Say::new(Act::Assert, EngConcept::Live)
                            .agent(Np::Addressee)
                            .place(Np::Name(place_name))
                            .certainty(cert)
                            .register(out_reg)
                            .said(),
                    );
                }
                let ans = Message {
                    act: mcl::Act::Assert,
                    speaker: Ent::Speaker,
                    addressee: Ent::Addressee,
                    certainty: mcl_certainty(cert),
                    source: Source::None,
                    nodes: vec![
                        Node::Ev {
                            concept: legend::concept("Come")?,
                            roles: vec![
                                (Role::Agent, NodeId(1)),
                                (Role::Goal, NodeId(2)),
                                (Role::Source, NodeId(3)),
                            ],
                            attrs: Attrs::NONE,
                        },
                        Node::En(Ent::Addressee),
                        Node::En(Ent::Unknown),
                        Node::En(Ent::Name(0)),
                    ],
                    names: vec![place_name],
                }
                .canonical();
                return plan_of_message(&ans, out_reg);
            }
            Node::En(Ent::Desc { concept: pc, count, qualities, given, .. }) => {
                let ans = Message {
                    act: mcl::Act::Assert,
                    speaker: Ent::Speaker,
                    addressee: Ent::Addressee,
                    certainty: mcl_certainty(cert),
                    source: Source::None,
                    nodes: vec![
                        Node::Ev {
                            concept: legend::concept("Come")?,
                            roles: vec![
                                (Role::Agent, NodeId(1)),
                                (Role::Goal, NodeId(2)),
                                (Role::Source, NodeId(3)),
                            ],
                            attrs: Attrs::NONE,
                        },
                        Node::En(Ent::Addressee),
                        Node::En(Ent::Unknown),
                        Node::En(Ent::Desc {
                            concept: *pc,
                            count: *count,
                            qualities: qualities.clone(),
                            of: None,
                            given: *given,
                        }),
                    ],
                    names: Vec::new(),
                }
                .canonical();
                return plan_of_message(&ans, out_reg);
            }
            _ => return None,
        }
    }

    // 4. Liking recall: "What do I like?", "Do I like X?"
    if ev_name == "Like" && matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Speaker))) {
        if is_wh && matches!(role_node(q_msg, ev_roles, Role::Theme), Some(Node::En(Ent::Asked))) {
            let held = best_held_for_asker(me, asker, g, |m, c, roles, attrs| {
                !attrs.negative
                    && legend::name_of(c) == "Like"
                    && matches!(role_node(m, roles, Role::Agent), Some(Node::En(Ent::Person(id))) if *id == asker.0)
                    && matches!(liked(m, roles), Some(Node::En(Ent::Desc { .. })))
            })?;
            let m = held.claim.message();
            let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
            let Some(Node::En(Ent::Desc { concept: lc, given, qualities, count, .. })) = liked(m, roles) else {
                return None;
            };
            let plural = count.is_none() && !*given && qualities.iter().any(|q| legend::name_of(*q) == "Plural");
            let cert = certainty_of_self_told(asker, held);
            if let Some(eng_lc) = eng_of_mcl(*lc) {
                return Some(
                    Say::new(Act::Assert, EngConcept::Like)
                        .agent(Np::Addressee)
                        .thing(if plural && !is_mass_concept(eng_lc) { Np::Bare(eng_lc) } else { np_for_good(eng_lc, *given) })
                        .certainty(cert)
                        .register(out_reg)
                        .said(),
                );
            }
        } else if is_if {
            if let Some(Node::En(Ent::Desc { concept: asked_c, given, qualities, count, .. })) = liked(q_msg, ev_roles) {
                let plural = count.is_none() && !*given && qualities.iter().any(|q| legend::name_of(*q) == "Plural");
                let held = best_held_for_asker(me, asker, g, |m, c, roles, _attrs| {
                    legend::name_of(c) == "Like"
                        && matches!(role_node(m, roles, Role::Agent), Some(Node::En(Ent::Person(id))) if *id == asker.0)
                        && matches!(
                            liked(m, roles),
                            Some(Node::En(Ent::Desc { concept: lc, .. })) if *lc == *asked_c
                        )
                })?;
                let neg = matches!(held.claim.message().nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative);
                let cert = certainty_of_self_told(asker, held);
                if let Some(eng_lc) = eng_of_mcl(*asked_c) {
                    return Some(
                        Say::new(Act::Assert, EngConcept::Like)
                            .agent(Np::Addressee)
                            .thing(if plural && !is_mass_concept(eng_lc) { Np::Bare(eng_lc) } else { np_for_good(eng_lc, *given) })
                            .negated(neg)
                            .certainty(cert)
                            .register(out_reg)
                            .said(),
                    );
                }
            }
        }
    }

    None
}

fn resolve_target_place(
    me: PersonId,
    reading: &Reading,
    q_msg: &Message,
    ev_roles: &[(Role, NodeId)],
    ctx: &Context,
    g: &Ground,
    known_places: &[PlaceId],
) -> Option<PlaceId> {
    let world = g.sim.world();
    let from = g.stands.iter().find(|s| s.who == me).map(|s| s.tile);
    let dist = |a: world::Pos, b: world::Pos| (a.x - b.x).abs().max((a.y - b.y).abs());
    let nearest_of_kinds = |kinds: &[PlaceKind]| -> Option<PlaceId> {
        if kinds.is_empty() {
            return None;
        }
        // Prefer a known place of `kinds` currently in discourse focus.
        for rec in ctx.referents() {
            if let RefKind::Place(pid) = rec.kind {
                if known_places.contains(&pid)
                    && world.places.get(pid.index()).is_some_and(|p| kinds.contains(&p.kind))
                {
                    return Some(pid);
                }
            }
        }
        known_places
            .iter()
            .copied()
            .filter_map(|pid| world.places.get(pid.index()))
            .filter(|p| kinds.contains(&p.kind))
            .min_by_key(|p| (from.map_or(0, |t| dist(t, p.entry)), p.id))
            .map(|p| p.id)
    };

    if let Some(place_node) = role_node(q_msg, ev_roles, Role::Place) {
        match place_node {
            Node::En(Ent::Place(pid)) => {
                let pid = PlaceId(*pid);
                return known_places.contains(&pid).then_some(pid);
            }
            Node::En(Ent::Record(rid)) => {
                if let Some(pid) = ctx.referents().get(usize::from(*rid)).and_then(|r| match r.kind {
                    RefKind::Place(pid) => Some(pid),
                    _ => None,
                }) {
                    return known_places.contains(&pid).then_some(pid);
                }
            }
            Node::En(Ent::Name(k)) => {
                let name = q_msg.names.get(usize::from(*k))?;
                return known_places
                    .iter()
                    .copied()
                    .find(|pid| world.places.get(pid.index()).is_some_and(|p| p.name.eq_ignore_ascii_case(name)));
            }
            Node::En(Ent::Desc { concept: pc, .. }) => {
                if legend::name_of(*pc) == "Place" {
                    if let Some(here) = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place) {
                        if known_places.contains(&here) {
                            return Some(here);
                        }
                    }
                } else if let Some(pid) = nearest_of_kinds(concepts::place_kinds_of_mcl(*pc)) {
                    return Some(pid);
                }
            }
            _ => {}
        }
    }

    // Check `reading.utt.content.place` for `Det::This` ("here") or explicit place name/kind.
    if let Some(c) = reading.utt.content.as_ref() {
        match &c.place {
            Arg::Name(name) => {
                if let Some(pid) = known_places
                    .iter()
                    .copied()
                    .find(|pid| world.places.get(pid.index()).is_some_and(|p| p.name.eq_ignore_ascii_case(name)))
                {
                    return Some(pid);
                }
            }
            Arg::Thing { concept: EngConcept::Place, det: Det::This, .. } => {
                if let Some(here) = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place) {
                    if known_places.contains(&here) {
                        return Some(here);
                    }
                }
            }
            Arg::Thing { concept, .. } => {
                if let Some(pid) = nearest_of_kinds(concepts::place_kinds_of_mcl(concept.mcl())) {
                    return Some(pid);
                }
            }
            _ => {}
        }
    }

    // Discourse focus fallback ("Who works there?"): highest-salience `RefKind::Place` or place focus concept.
    if let Some(pid) = ctx
        .referents()
        .iter()
        .filter_map(|r| match r.kind {
            RefKind::Place(pid) if known_places.contains(&pid) => Some((r.salience, r.turn, pid)),
            _ => None,
        })
        .max_by_key(|&(sal, turn, pid)| (sal, turn, Reverse(pid)))
        .map(|(_, _, pid)| pid)
    {
        return Some(pid);
    }

    for fc in ctx.focus_concepts() {
        if let Some(pid) = nearest_of_kinds(concepts::place_kinds_of_mcl(fc)) {
            return Some(pid);
        }
    }

    None
}

fn reply_who_works_at(
    me: PersonId,
    asker: PersonId,
    reading: &Reading,
    q_msg: &Message,
    ev_concept: mcl::Concept,
    ev_roles: &[(Role, NodeId)],
    ctx: &Context,
    g: &Ground,
    reg: Register,
) -> Option<SpeechPlan> {
    let is_wh = q_msg.act == mcl::Act::AskWh || matches!(reading.utt.act, Act::AskWh(Wh::Who));
    if !is_wh || legend::name_of(ev_concept) != "Labour" {
        return None;
    }
    if !matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Asked))) {
        return None;
    }
    let known_places = known_places_of(me, g);
    let target_pid = resolve_target_place(me, reading, q_msg, ev_roles, ctx, g, &known_places)?;
    let place_name = g.sim.world().places.get(target_pid.index())?.name.clone();
    let out_reg = direct(reg);

    let mut best_other: Option<(&Held, PersonId)> = None;
    let mut self_works = false;
    for h in g.soc.minds.held_of(me) {
        let m = h.claim.message();
        let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { continue };
        if attrs.negative {
            continue;
        }
        let name = legend::name_of(*concept);
        if !matches!(name, "Labour" | "Be" | "Sell") {
            continue;
        }
        if !matches!(role_node(m, roles, Role::Place), Some(Node::En(Ent::Place(pid))) if *pid == target_pid.0) {
            continue;
        }
        let subj_role = if name == "Be" { Role::Theme } else { Role::Agent };
        let Some(Node::En(Ent::Person(wid))) = role_node(m, roles, subj_role) else { continue };
        let worker = PersonId(*wid);
        if worker == me {
            self_works = true;
        } else if worker != asker
            && best_other.is_none_or(|(bh, bw)| {
                (h.confidence.0, Reverse(worker)) > (bh.confidence.0, Reverse(bw))
            })
        {
            best_other = Some((h, worker));
        }
    }

    if self_works {
        return Some(
            Say::new(Act::Assert, EngConcept::WorkV)
                .agent(Np::Speaker)
                .place(Np::Name(place_name))
                .certainty(Certainty::Sure)
                .register(out_reg)
                .said(),
        );
    }

    let (held, worker) = best_other?;
    let worker_name = g.sim.world().people.get(worker.index())?.name.clone();
    let cert = if held.evidence >= world::Evidence::Witnessed && held.confidence >= Unit::from_percent(75) {
        Certainty::Sure
    } else if held.confidence >= Unit::from_percent(50) {
        Certainty::Think
    } else {
        Certainty::Guess
    };
    Some(
        Say::new(Act::Assert, EngConcept::WorkV)
            .agent(Np::Name(worker_name))
            .place(Np::Name(place_name))
            .certainty(cert)
            .register(out_reg)
            .said(),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SupplyQueryKind {
    Who,
    Where,
    PurposeNeed,
}

struct SupplyQuery {
    kind: SupplyQueryKind,
    verb_name: &'static str,
    target_c: mcl::Concept,
    purpose_v: Option<mcl::Concept>,
    /// The goods were asked in the plural ("apples"), so they are named in the plural (docs/lingua.md 19.6).
    plural: bool,
}

/// Whether the goods of a question are a plural with no number (the legend's `Plural` quality of the description).
fn asks_plural(m: &Message, roles: &[(Role, NodeId)]) -> bool {
    [Role::Theme, Role::Patient].into_iter().any(|r| {
        matches!(role_node(m, roles, r), Some(Node::En(Ent::Desc { qualities, count: None, .. })) if qualities.iter().any(|q| legend::name_of(*q) == "Plural"))
    })
}

fn extract_purpose_verb(reading: &Reading, m: &Message, roles: &[(Role, NodeId)]) -> Option<mcl::Concept> {
    if let Some(pnode) = role_node(m, roles, Role::Purpose) {
        match pnode {
            Node::Ev { concept, .. } => return Some(*concept),
            Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| e.class == Class::Event) => {
                return Some(*concept);
            }
            _ => {}
        }
    }
    if let Some(Node::Op { op: Op::SoThat, args }) = m.nodes.first() {
        if let Some(Node::Ev { concept, .. }) = args.get(1).and_then(|id| m.nodes.get(usize::from(id.0))) {
            return Some(*concept);
        }
    }
    for n in &m.nodes {
        if let Node::Op { op: Op::Rel, args } = n {
            if let Some(Node::Ev { concept, .. }) = args.get(1).and_then(|id| m.nodes.get(usize::from(id.0))) {
                return Some(*concept);
            }
        }
    }
    if let Some(c) = reading.utt.content.as_ref() {
        if let Some(r) = c.reason.as_ref() {
            if r.pred.is_verb() {
                return Some(r.pred.mcl());
            }
        }
        if let Some(l) = c.link.as_ref() {
            if let Some(o) = l.others.first() {
                if o.pred.is_verb() {
                    return Some(o.pred.mcl());
                }
            }
        }
    }
    None
}

fn parse_supply_query(
    reading: &Reading,
    q_msg: &Message,
    ev_concept: mcl::Concept,
    ev_roles: &[(Role, NodeId)],
) -> Option<SupplyQuery> {
    let ev_name = legend::name_of(ev_concept);
    let is_wh = q_msg.act == mcl::Act::AskWh || matches!(reading.utt.act, Act::AskWh(_));

    let good_from_roles = || -> Option<mcl::Concept> {
        [Role::Theme, Role::Patient]
            .into_iter()
            .find_map(|r| match role_node(q_msg, ev_roles, r) {
                Some(Node::En(Ent::Desc { concept, .. }))
                    if legend::get(*concept).is_some_and(|e| matches!(e.class, Class::Thing | Class::Material)) =>
                {
                    Some(*concept)
                }
                _ => None,
            })
    };

    if is_wh {
        let asks_who = matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Asked)))
            || reading.utt.act == Act::AskWh(Wh::Who);
        if asks_who && matches!(ev_name, "Sell" | "Make" | "Build" | "Have" | "Own") {
            let target_c = good_from_roles()?;
            let purpose_v = extract_purpose_verb(reading, q_msg, ev_roles);
            return Some(SupplyQuery { kind: SupplyQueryKind::Who, verb_name: ev_name, target_c, purpose_v, plural: asks_plural(q_msg, ev_roles) });
        }

        let asks_where = [Role::Place, Role::Source]
            .into_iter()
            .any(|r| matches!(role_node(q_msg, ev_roles, r), Some(Node::En(Ent::Asked))))
            || reading.utt.act == Act::AskWh(Wh::Where);
        if asks_where && matches!(ev_name, "Buy" | "Take" | "Find" | "Sell" | "Make" | "Build" | "Have") {
            let target_c = good_from_roles()?;
            let purpose_v = extract_purpose_verb(reading, q_msg, ev_roles);
            return Some(SupplyQuery { kind: SupplyQueryKind::Where, verb_name: ev_name, target_c, purpose_v, plural: asks_plural(q_msg, ev_roles) });
        }
    }

    // Purpose-qualified need: "I need a tool to cut wood." (only when a purpose verb is present, never plain "I need an axe.")
    if matches!(q_msg.act, mcl::Act::Assert | mcl::Act::Request)
        && matches!(ev_name, "Need" | "Want")
        && matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Speaker)))
    {
        let target_c = good_from_roles()?;
        let purpose_v = extract_purpose_verb(reading, q_msg, ev_roles)?;
        return Some(SupplyQuery { kind: SupplyQueryKind::PurposeNeed, verb_name: ev_name, target_c, purpose_v: Some(purpose_v), plural: asks_plural(q_msg, ev_roles) });
    }

    None
}

fn expand_targets(target_c: mcl::Concept, purpose_v: Option<mcl::Concept>) -> Vec<mcl::Concept> {
    let mut out = vec![target_c];
    for child in dict::inverse(target_c, Rel::KindOf) {
        if !out.contains(&child) {
            out.push(child);
        }
        for grand in dict::inverse(child, Rel::KindOf) {
            if !out.contains(&grand) {
                out.push(grand);
            }
        }
    }
    if let Some(verb_c) = purpose_v {
        let direct_matches: Vec<mcl::Concept> = out
            .iter()
            .copied()
            .filter(|&c| dict::related(c, Rel::UsedFor).contains(&verb_c))
            .collect();
        if !direct_matches.is_empty() {
            return direct_matches;
        }
        let broad_matches: Vec<mcl::Concept> = out
            .iter()
            .copied()
            .filter(|&c| dict::related(c, Rel::UsedFor).iter().any(|&u| dict::is_a(verb_c, u)))
            .collect();
        if !broad_matches.is_empty() {
            return broad_matches;
        }
    }
    out
}

fn status_rank(s: EpistemicStatus) -> u8 {
    match s {
        EpistemicStatus::Supported => 2,
        EpistemicStatus::AttributedOnly => 1,
        EpistemicStatus::Contested => 0,
    }
}

fn is_ready_stocked_good(good_c: mcl::Concept, target_c: mcl::Concept) -> bool {
    let stocked = !concepts::things_of_mcl(good_c).is_empty() || concepts::item_of_mcl(good_c).is_some();
    if legend::name_of(target_c) == "Food" {
        let eat_c = legend::concept("Eat");
        return stocked && eat_c.is_some_and(|e| dict::related(good_c, Rel::UsedFor).contains(&e));
    }
    stocked
}

fn reply_where_to_rest(
    me: PersonId,
    reading: &Reading,
    q_msg: &Message,
    ev_concept: mcl::Concept,
    ev_roles: &[(Role, NodeId)],
    g: &Ground,
    reg: Register,
) -> Option<SpeechPlan> {
    let ev_name = legend::name_of(ev_concept);
    let is_where = q_msg.act == mcl::Act::AskWh || reading.utt.act == Act::AskWh(Wh::Where);
    if !is_where || !matches!(ev_name, "Stay") {
        return None;
    }
    if !matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Speaker))) {
        return None;
    }
    let known = known_places_of(me, g);
    let world = g.sim.world();
    let from = g.stands.iter().find(|s| s.who == me).map(|s| s.tile);
    let dist = |a: world::Pos, b: world::Pos| (a.x - b.x).abs().max((a.y - b.y).abs());
    let inn = known
        .iter()
        .copied()
        .filter_map(|pid| world.places.get(pid.index()))
        .filter(|p| p.kind == PlaceKind::Tavern)
        .min_by_key(|p| (from.map_or(0, |t| dist(t, p.entry)), p.id))?;
    Some(
        Say::new(Act::Offer, EngConcept::Stay)
            .agent(Np::Addressee)
            .place(Np::Name(inn.name.clone()))
            .register(direct(reg))
            .said(),
    )
}

fn reply_supply_join(
    me: PersonId,
    asker: PersonId,
    sq: &SupplyQuery,
    ctx: &Context,
    g: &Ground,
    now: GameTime,
    reg: Register,
) -> Option<SpeechPlan> {
    let targets = expand_targets(sq.target_c, sq.purpose_v);
    let focus = ctx.focus_concepts();
    let recalled = g.soc.minds.held_about(me, &targets, &focus, 2, now);
    let known_places = known_places_of(me, g);
    let world = g.sim.world();
    let out_reg = direct(reg);

    #[derive(Clone, Copy)]
    struct Cand {
        seller: PersonId,
        good_c: mcl::Concept,
        work: Option<PlaceId>,
        status: EpistemicStatus,
        conf: Unit,
    }

    let mut cands: Vec<Cand> = Vec::new();
    for rec in &recalled {
        let m = rec.held.claim.message();
        let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { continue };
        if attrs.negative {
            continue;
        }
        let vname = legend::name_of(*concept);
        if matches!(vname, "Sell" | "Make" | "Build" | "Have" | "Own") {
            let Some(Node::En(Ent::Person(sid))) = role_node(m, roles, Role::Agent) else { continue };
            let seller = PersonId(*sid);
            if seller == asker && seller != me {
                continue;
            }
            let Some(Node::En(Ent::Desc { concept: gc, .. })) = role_node(m, roles, Role::Theme) else { continue };
            if !targets.contains(gc) {
                continue;
            }
            let work = match role_node(m, roles, Role::Place) {
                Some(Node::En(Ent::Place(pid))) => Some(PlaceId(*pid)),
                _ => held_workplace_of(me, seller, g),
            };
            cands.push(Cand { seller, good_c: *gc, work, status: rec.status, conf: rec.held.confidence });
        } else if vname == "Be" {
            let Some(Node::En(Ent::Person(sid))) = role_node(m, roles, Role::Theme) else { continue };
            let seller = PersonId(*sid);
            if seller == asker && seller != me {
                continue;
            }
            let Some(Node::En(Ent::Desc { concept: tc, .. })) = role_node(m, roles, Role::Quality) else { continue };
            if legend::get(*tc).is_none_or(|e| e.class != Class::Trade) {
                continue;
            }
            let work = match role_node(m, roles, Role::Place) {
                Some(Node::En(Ent::Place(pid))) => Some(PlaceId(*pid)),
                _ => held_workplace_of(me, seller, g),
            };
            for &gc in &targets {
                if dict::related(gc, Rel::SoldBy).contains(tc) {
                    cands.push(Cand { seller, good_c: gc, work, status: rec.status, conf: rec.held.confidence });
                }
            }
        }
    }

    // Also check if `me` currently holds counter/trade stock of one of `targets` in `g.living`.
    if g.living.is_some() {
        if let Some(me_person) = world.people.get(me.index()) {
            if let Some(me_tc) = concepts::mcl_of_trade(&me_person.trade) {
                for &gc in &targets {
                    if dict::related(gc, Rel::SoldBy).contains(&me_tc)
                        && concepts::things_of_mcl(gc).iter().any(|&k| !own_things(g, me, k).is_empty())
                        && !cands.iter().any(|c| c.seller == me && c.good_c == gc)
                    {
                        cands.push(Cand {
                            seller: me,
                            good_c: gc,
                            work: Some(me_person.work),
                            status: EpistemicStatus::Supported,
                            conf: Unit::from_percent(95),
                        });
                    }
                }
            }
        }
    }

    if sq.kind == SupplyQueryKind::Where {
        cands.retain(|c| c.work.is_some_and(|pid| known_places.contains(&pid) && world.places.get(pid.index()).is_some()));
    }

    let best = cands.into_iter().max_by_key(|c| {
        let exact = c.good_c == sq.target_c;
        let ready = is_ready_stocked_good(c.good_c, sq.target_c);
        let is_self = c.seller == me;
        let has_work = c.work.is_some();
        (
            exact,
            ready,
            is_self,
            has_work,
            status_rank(c.status),
            c.conf.0,
            Reverse(c.good_c.0),
            Reverse(c.seller.0),
        )
    })?;

    let eng_good = eng_of_mcl(best.good_c)?;
    let good_np = if sq.plural && !is_mass_concept(eng_good) { Np::Bare(eng_good) } else { np_for_good(eng_good, false) };
    let ans_verb = match sq.verb_name {
        "Make" => EngConcept::Make,
        "Build" => EngConcept::Build,
        "Have" | "Own" => EngConcept::Have,
        _ => EngConcept::Sell,
    };

    if best.seller == me {
        return match sq.kind {
            SupplyQueryKind::Who | SupplyQueryKind::PurposeNeed => Some(
                Say::new(Act::Assert, ans_verb)
                    .agent(Np::Speaker)
                    .thing(good_np)
                    .certainty(Certainty::Sure)
                    .register(out_reg)
                    .said(),
            ),
            SupplyQueryKind::Where => {
                let work_pid = best.work?;
                let place_name = world.places.get(work_pid.index())?.name.clone();
                Some(
                    Say::new(Act::Assert, EngConcept::Sell)
                        .agent(Np::Speaker)
                        .thing(good_np)
                        .place(Np::Name(place_name))
                        .certainty(Certainty::Sure)
                        .register(out_reg)
                        .said(),
                )
            }
        };
    }

    let cert = certainty_of_recalled(best.status, best.conf);
    let seller_name = world.people.get(best.seller.index())?.name.clone();
    match sq.kind {
        SupplyQueryKind::Who => Some(
            Say::new(Act::Assert, ans_verb)
                .agent(Np::Name(seller_name))
                .thing(good_np)
                .certainty(cert)
                .register(out_reg)
                .said(),
        ),
        SupplyQueryKind::Where | SupplyQueryKind::PurposeNeed => {
            if let Some(work_pid) = best.work.filter(|pid| known_places.contains(pid)) {
                let place_name = world.places.get(work_pid.index())?.name.clone();
                if cert == Certainty::Sure {
                    let buy_or_find = if sq.verb_name == "Find" { EngConcept::Find } else { EngConcept::Buy };
                    return Some(
                        Say::new(Act::Offer, buy_or_find)
                            .agent(Np::Addressee)
                            .thing(good_np)
                            .place(Np::Name(place_name))
                            .register(out_reg)
                            .said(),
                    );
                }
                return Some(
                    Say::new(Act::Assert, EngConcept::Sell)
                        .agent(Np::Name(seller_name))
                        .thing(good_np)
                        .place(Np::Name(place_name))
                        .certainty(cert)
                        .register(out_reg)
                        .said(),
                );
            }
            if sq.kind == SupplyQueryKind::PurposeNeed {
                return Some(
                    Say::new(Act::Assert, EngConcept::Sell)
                        .agent(Np::Name(seller_name))
                        .thing(good_np)
                        .certainty(cert)
                        .register(out_reg)
                        .said(),
                );
            }
            None
        }
    }
}

/// Answers multi-hop concept join questions and wide told-fact recall purely from `me`'s `know::Minds`
/// and `lingua::mcl::dict` (never inventing ground truth `me` could not know).
pub fn reply(
    me: PersonId,
    asker: PersonId,
    reading: &Reading,
    ctx: &Context,
    g: &Ground,
    now: GameTime,
    reg: Register,
) -> Option<SpeechPlan> {
    let (q_msg, _) = reading_to_mcl(reading);
    let (ev_concept, ev_roles, ev_attrs) = unwrap_question_event(&q_msg)?;
    if ev_attrs.negative {
        return None;
    }

    if let Some(plan) = reply_told_about_asker(me, asker, reading, &q_msg, ev_concept, ev_roles, g, reg) {
        return Some(plan);
    }
    if let Some(plan) = reply_who_works_at(me, asker, reading, &q_msg, ev_concept, ev_roles, ctx, g, reg) {
        return Some(plan);
    }
    if let Some(plan) = reply_where_to_rest(me, reading, &q_msg, ev_concept, ev_roles, g, reg) {
        return Some(plan);
    }
    if let Some(sq) = parse_supply_query(reading, &q_msg, ev_concept, ev_roles) {
        return reply_supply_join(me, asker, &sq, ctx, g, now, reg);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hear::{normalise_with, Hearing};
    use crate::lore_seed::seed_residents;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use lingua::english::{Content, Engine, LanguageContext, LanguageEngine, Utterance};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    fn setup_town() -> (Sim, Society, Projects, Vec<Stand>, PersonId) {
        let _ = crate::answer::old_composer();
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let player = PersonId(world.people.len() as u32);
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona {
            sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
            temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: player, place: None, tile: Pos::new(0, 0) });
        (sim, soc, Projects::new(), stands, player)
    }

    fn parse_question(line: &str) -> Reading {
        let a = Engine.analyze(line, &LanguageContext::everything());
        if let Some(r) = a.readings.into_iter().next() {
            return r;
        }
        // Fallback for stranded-preposition origin question when tested before parallel language packet 9L2 merges.
        if line == "Where do I come from?" || line == "Where am I from?" {
            let mut c = Content::new(EngConcept::Come);
            c.agent = Arg::Speaker;
            c.place = Arg::Asked;
            return Reading {
                utt: Utterance { act: Act::AskWh(Wh::Where), content: Some(c), cue: None },
                confidence: 100,
                certainty: Certainty::Sure,
            };
        }
        panic!("no reading for {line:?}");
    }

    fn ask_combine(
        me: PersonId,
        asker: PersonId,
        line: &str,
        sim: &Sim,
        soc: &Society,
        projects: &Projects,
        stands: &[Stand],
        now: GameTime,
    ) -> Option<String> {
        let r = parse_question(line);
        let mut ctx = Context::new(0);
        ctx.owner = Some(asker);
        let g = Ground { sim, soc, living: None, projects, stands: stands.to_vec(), quote: None };
        let plan = reply(me, asker, &r, &ctx, &g, now, Register::Plain)?;
        Some(Engine.realize(&plan, &LanguageContext::everything()).text)
    }

    #[test]
    fn combine_answers_where_to_buy_food_and_who_sells_bread_from_memory_and_self() {
        let (sim, mut soc, projects, stands, player) = setup_town();
        let now = GameTime(10 * GameTime::HOUR);
        let world = sim.world();

        let host = world.people.iter().find(|p| p.trade == "host").expect("a host").id;
        let inn_name = world.place(world.people[host.index()].work).name.clone();
        let farmer = world.people.iter().find(|p| p.trade == "farmer").expect("a farmer").id;
        let lonely_warden = world.people.iter().find(|p| p.trade == "warden").expect("a warden").id;

        // Clear all pre-existing familiarity for `farmer` and `lonely_warden`, then introduce `farmer` to `host`.
        for other in &world.people {
            let f_rel = soc.minds.relation(farmer, other.id);
            if f_rel.familiarity > 0 {
                soc.minds.adjust(farmer, other.id, -i16::from(f_rel.familiarity), 0, 0);
            }
            let w_rel = soc.minds.relation(lonely_warden, other.id);
            if w_rel.familiarity > 0 {
                soc.minds.adjust(lonely_warden, other.id, -i16::from(w_rel.familiarity), 0, 0);
            }
        }
        soc.minds.adjust(farmer, host, 60, 0, 0);

        seed_residents(&mut soc.minds, world, now);

        // 1. Host answers "Who sells bread?" in 1st person: "I sell bread."
        let host_bread = ask_combine(host, player, "Who sells bread?", &sim, &soc, &projects, &stands, now);
        assert_eq!(host_bread.as_deref(), Some("I sell bread."));

        // 2. Farmer who met host answers "Where can I buy food?" via Food -> Bread/Meal -> SoldBy -> Host at the inn.
        let farmer_food = ask_combine(farmer, player, "Where can I buy food?", &sim, &soc, &projects, &stands, now)
            .expect("farmer who met host should answer where to buy food");
        assert!(
            farmer_food.contains(&inn_name),
            "expected farmer to direct to inn {inn_name:?}, got {farmer_food:?}"
        );
        assert!(
            farmer_food.contains("bread") || farmer_food.contains("meal"),
            "expected food join via bread/meal, got {farmer_food:?}"
        );

        // 3. Resident who met nobody (and sells no food) returns `None` (-> "I don't know."), plus visitor with empty Minds returns `None`.
        assert_eq!(
            ask_combine(lonely_warden, player, "Where can I buy food?", &sim, &soc, &projects, &stands, now),
            None
        );
        assert_eq!(
            ask_combine(lonely_warden, player, "Who sells bread?", &sim, &soc, &projects, &stands, now),
            None
        );
        assert_eq!(
            ask_combine(player, host, "Where can I buy food?", &sim, &soc, &projects, &stands, now),
            None
        );
    }

    /// A plural question gets a plural answer and a singular one a singular (docs/lingua.md 19.6): "Where can I buy apples?"
    /// is answered "... sells apples at ...", never "an apple"; "Who sells an axe?" keeps "an axe".
    #[test]
    fn plural_question_gets_plural_answer() {
        let (sim, mut soc, projects, stands, player) = setup_town();
        let now = GameTime(10 * GameTime::HOUR);
        seed_residents(&mut soc.minds, sim.world(), now);
        let mut said: Vec<(String, String)> = Vec::new();
        for p in sim.world().people.iter().take(16) {
            for line in ["Who sells apples?", "Where can I buy apples?", "Who sells an apple?", "Where can I buy an apple?", "Who sells an axe?"] {
                if let Some(a) = ask_combine(p.id, player, line, &sim, &soc, &projects, &stands, now) {
                    said.push((line.to_string(), a));
                }
            }
        }
        let of = |line: &str| said.iter().filter(|(l, _)| l == line).map(|(_, a)| a.as_str()).collect::<Vec<_>>();
        let (who, wh) = (of("Who sells apples?"), of("Where can I buy apples?"));
        assert!(who.len() >= 3 && wh.len() >= 3, "answers: {who:?} {wh:?}");
        for a in who.iter().chain(wh.iter()) {
            assert!(a.contains("apples") && !a.contains("an apple"), "plural asked, plural answered: {a:?}");
        }
        assert!(wh.iter().any(|a| a.contains(" sells apples at ")), "a seller named: {wh:?}");
        assert!(who.iter().any(|a| a.ends_with(" sells apples.")), "a seller named: {who:?}");
        for a in of("Who sells an apple?").iter().chain(of("Where can I buy an apple?").iter()) {
            assert!(a.contains("an apple") && !a.contains("apples"), "singular asked, singular answered: {a:?}");
        }
        let axe = of("Who sells an axe?");
        assert!(!axe.is_empty() && axe.iter().all(|a| a.contains("an axe") && !a.contains("axes")), "{axe:?}");
    }

    #[test]
    fn combine_recalls_told_trade_need_origin_and_liking() {
        let (sim, mut soc, projects, stands, player) = setup_town();
        let now = GameTime(10 * GameTime::HOUR);
        let host = sim.world().people.iter().find(|p| p.trade == "host").expect("a host").id;
        seed_residents(&mut soc.minds, sim.world(), now);

        let no_names = |_: &str| -> Option<PersonId> { None };
        let h = Hearing { listener: host, speaker: player, trust: 0, now, known: &no_names };
        for told in [
            "I am a carpenter.",
            "I come from the coast.",
            "I like fish.",
            "I need an axe.",
        ] {
            let r = Engine
                .analyze(told, &LanguageContext::everything())
                .readings
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("no reading for {told:?}"));
            let heard = normalise_with(&r, &h, true, 100).unwrap_or_else(|e| panic!("{told:?} refused: {e:?}"));
            soc.minds.hear_held(host, heard.held, now);
        }

        let later = GameTime(now.0 + GameTime::HOUR);
        let need = ask_combine(host, player, "What do I need?", &sim, &soc, &projects, &stands, later)
            .expect("recalls told need");
        assert_eq!(need, "You need an axe.");

        let trade = ask_combine(host, player, "Do you remember what I do?", &sim, &soc, &projects, &stands, later)
            .expect("recalls told trade");
        assert!(
            matches!(trade.as_str(), "You are a builder." | "You are a carpenter."),
            "unexpected trade recall wording: {trade:?}"
        );

        let origin = ask_combine(host, player, "Where do I come from?", &sim, &soc, &projects, &stands, later)
            .expect("recalls told origin");
        assert_eq!(origin, "You come from the coast.");

        let like = ask_combine(host, player, "What do I like?", &sim, &soc, &projects, &stands, later)
            .expect("recalls told liking");
        assert!(
            matches!(like.as_str(), "You like fish." | "You like a fish."),
            "unexpected liking recall wording: {like:?}"
        );
    }
}
