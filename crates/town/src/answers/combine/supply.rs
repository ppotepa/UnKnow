//! Supply questions: where to rest, who sells what and where it is found.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SupplyQueryKind {
    Who,
    Where,
    PurposeNeed,
}

pub(super) struct SupplyQuery {
    kind: SupplyQueryKind,
    verb_name: &'static str,
    target_c: mcl::Concept,
    purpose_v: Option<mcl::Concept>,
    /// The goods were asked in the plural ("apples"), so they are named in the plural (docs/lingua.md 19.6).
    plural: bool,
}

/// Whether the goods of a question are a plural with no number (the legend's `Plural` quality of the description).
pub(super) fn asks_plural(m: &Message, roles: &[(Role, NodeId)]) -> bool {
    [Role::Theme, Role::Patient].into_iter().any(|r| {
        matches!(role_node(m, roles, r), Some(Node::En(Ent::Desc { qualities, count: None, .. })) if qualities.iter().any(|q| legend::name_of(*q) == "Plural"))
    })
}

pub(super) fn extract_purpose_verb(reading: &Reading, m: &Message, roles: &[(Role, NodeId)]) -> Option<mcl::Concept> {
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

pub(super) fn parse_supply_query(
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
        // where the one asked gets its own stuff is a question of its source, not of who sells it
    let own_source = ev_name == "Take" && matches!(role_node(q_msg, ev_roles, Role::Agent), Some(Node::En(Ent::Addressee)));
    if asks_where && !own_source && matches!(ev_name, "Buy" | "Take" | "Find" | "Sell" | "Make" | "Build" | "Have") {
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

pub(super) fn expand_targets(target_c: mcl::Concept, purpose_v: Option<mcl::Concept>) -> Vec<mcl::Concept> {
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

pub(super) fn status_rank(s: EpistemicStatus) -> u8 {
    match s {
        EpistemicStatus::Supported => 2,
        EpistemicStatus::AttributedOnly => 1,
        EpistemicStatus::Contested => 0,
    }
}

pub(super) fn is_ready_stocked_good(good_c: mcl::Concept, target_c: mcl::Concept) -> bool {
    let stocked = !concepts::things_of_mcl(good_c).is_empty() || concepts::item_of_mcl(good_c).is_some();
    if legend::name_of(target_c) == "Food" {
        let eat_c = legend::concept("Eat");
        return stocked && eat_c.is_some_and(|e| dict::related(good_c, Rel::UsedFor).contains(&e));
    }
    stocked
}

pub(super) fn reply_where_to_rest(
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
    let from = g.stands.iter().find(|s| s.who == me).map(|s| s.tile());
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

pub(super) fn reply_supply_join(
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
