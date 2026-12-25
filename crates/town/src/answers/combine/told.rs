//! Answers about what the asker was told, and who works where (a join over the held claims).

use super::*;

pub(super) fn reply_told_about_asker(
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
            // A former trade ("I used to be a soldier") is no trade of now.
            if attrs.negative || legend::name_of(c) != "Be" || matches!(attrs.tense, Some((mcl::Tense::Past, _))) {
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
            certainty: cert,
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
        return crate::speech::default_tongue().plan_of(&ans, out_reg);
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
            certainty: cert,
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
        return crate::speech::default_tongue().plan_of(&ans, out_reg);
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
                    certainty: cert,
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
                return crate::speech::default_tongue().plan_of(&ans, out_reg);
            }
            Node::En(Ent::Desc { concept: pc, count, qualities, given, .. }) => {
                let ans = Message {
                    act: mcl::Act::Assert,
                    speaker: Ent::Speaker,
                    addressee: Ent::Addressee,
                    certainty: cert,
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
                return crate::speech::default_tongue().plan_of(&ans, out_reg);
            }
            _ => return None,
        }
    }

    // 4. Liking recall: "What do I like?", "Do I like X?"
    if ev_name == "Like" && matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Speaker))) {
        if is_wh && matches!(liked(q_msg, ev_roles), Some(Node::En(Ent::Asked))) {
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

pub(super) fn resolve_target_place(
    me: PersonId,
    reading: &Reading,
    q_msg: &Message,
    ev_roles: &[(Role, NodeId)],
    ctx: &Context,
    g: &Ground,
    known_places: &[PlaceId],
) -> Option<PlaceId> {
    let world = g.sim.world();
    let from = g.stands.iter().find(|s| s.who == me).map(|s| s.tile());
    let dist = |a: world::Pos, b: world::Pos| (a.x - b.x).abs().max((a.y - b.y).abs());
    let nearest_of_kinds = |kind: lingua::mcl::Concept| -> Option<PlaceId> {
        let kinds = concepts::place_kinds_of_mcl(kind);
        let is_kind = |p: &world::Place| crate::answers::place::is_of_mcl(world, p, kinds, kind);
        if kinds.is_empty() {
            return None;
        }
        // Prefer a known place of `kinds` currently in discourse focus.
        for rec in ctx.referents() {
            if let RefKind::Place(pid) = rec.kind {
                if known_places.contains(&pid)
                    && world.places.get(pid.index()).is_some_and(is_kind)
                {
                    return Some(pid);
                }
            }
        }
        known_places
            .iter()
            .copied()
            .filter_map(|pid| world.places.get(pid.index()))
            .filter(|p| is_kind(p))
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
                } else if let Some(pid) = nearest_of_kinds(*pc) {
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
                if let Some(pid) = nearest_of_kinds(concept.mcl()) {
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
        if let Some(pid) = nearest_of_kinds(fc) {
            return Some(pid);
        }
    }

    None
}

pub(super) fn reply_who_works_at(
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
    for h in crate::answers::hush::held_of(&g.soc.minds, me) {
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
