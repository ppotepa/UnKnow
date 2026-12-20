//! The reading of nodes into a gist.

use super::*;

pub(super) fn ent_ref(e: &Ent) -> Option<Who> {
    match e {
        Ent::Unknown => Some(Who::Unknown),
        Ent::Person(p) => Some(Who::Person(PersonId(*p))),
        Ent::Desc { concept, count, qualities, of: None, .. } if qualities.is_empty() => {
            let name = legend::name_of(*concept);
            if *count == Some(0) && name == "Boar" {
                return Some(Who::SomeBeast);
            }
            if count.is_none() && name == "Person" {
                return Some(Who::Someone);
            }
            if count.is_none() && name == "Town" {
                return Some(Who::Town);
            }
            if count.is_none() && name == "Thing" {
                return Some(Who::Unspecified);
            }
            if let Some(k) = TRADES.decode(e) {
                return Some(Who::Kind(k));
            }
            ANIMALS.decode(e).map(Who::Beast)
        }
        _ => None,
    }
}

pub(super) fn node_thing(n: &Node) -> Option<Stuff> {
    match n {
        Node::En(Ent::Unknown) => Some(Stuff::None),
        Node::Nu { n, coins: true } => u16::try_from(*n).ok().map(Stuff::Coins),
        Node::En(e @ Ent::Desc { concept, count: None, qualities, of: None, .. }) if qualities.is_empty() => {
            match legend::name_of(*concept) {
                "Field" => Some(Stuff::Fields),
                "Stores" => Some(Stuff::Stores),
                "Help" => Some(Stuff::Help),
                "Work" => Some(Stuff::Work),
                _ => ITEMS.decode(e)
                    .map(Stuff::Item)
                    .or_else(|| FEELINGS.decode(e).map(Stuff::Feeling)),
            }
        }
        Node::En(e @ Ent::Desc { .. }) => ITEMS.decode(e)
            .map(Stuff::Item)
            .or_else(|| FEELINGS.decode(e).map(Stuff::Feeling)),
        _ => None,
    }
}

pub(super) fn node_time(n: &Node) -> Option<Moment> {
    match n {
        Node::En(Ent::Unknown) => Some(Moment::Unknown),
        Node::En(Ent::Desc { concept, count: Some(hour @ 0..=24), .. })
            if legend::name_of(*concept) == "ClockHour" => Some(Moment::ClockHour(*hour as u8)),
        Node::Nu { n, coins: false } => Some(Moment::Day(*n)),
        Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) if legend::name_of(*concept) == "Day" => {
            match (count, qualities.as_slice()) {
                (Some(c), []) => Some(Moment::About(u32::from(*c))),
                (None, [q]) if *q == cn("Near") => Some(Moment::Lately),
                (None, [q]) if *q == cn("Far") => Some(Moment::LongAgo),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn node_place(m: &Message, n: &Node) -> Option<Site> {
    match n {
        Node::En(Ent::Unknown) => Some(Site::Unknown),
        Node::En(Ent::Place(p)) => Some(Site::At(PlaceId(*p))),
        Node::En(Ent::Desc { concept, count, qualities, of, .. }) => {
            let name = legend::name_of(*concept);
            match (name, count, qualities.as_slice(), of) {
                ("Town", None, [], None) => Some(Site::InTown),
                ("Place", None, [q], None) if *q == cn("Far") => Some(Site::Outside),
                ("Place", Some(k), [q], None) if *q == cn("Far") => u8::try_from(*k).ok().map(Site::Wild),
                ("Place", None, [q], Some(x)) if *q == cn("Near") => match m.nodes.get(x.0 as usize)? {
                    Node::En(Ent::Place(p)) => Some(Site::Near(PlaceId(*p))),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn read(m: &Message) -> Result<Gist, Vec<&'static str>> {
    let mut err: Vec<&'static str> = Vec::new();
    let bad = |e: &'static str, err: &mut Vec<&'static str>| {
        if !err.contains(&e) {
            err.push(e);
        }
    };
    if m.speaker != Ent::Speaker || m.addressee != Ent::Addressee {
        bad("header", &mut err);
    }
    if m.source != Source::None {
        bad("source", &mut err);
    }
    let Some(root) = m.nodes.first() else { return Err(vec!["shape"]) };
    let (ev_id, wants) = match root {
        Node::Ev { .. } => (NodeId(0), None),
        Node::Op { op: Op::Wants, args } if args.len() == 2 => (args[1], Some(args[0])),
        _ => return Err(vec!["shape"]),
    };
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(ev_id.0 as usize) else { return Err(vec!["shape"]) };
    let name = legend::name_of(*concept);
    let Some((patient_role, thing_role)) = verb_info(name) else {
        return Err(vec!["concept"]);
    };
    if attrs.tense.is_some() || attrs.aspect.is_some() || attrs.modality != Modality::None {
        bad("attribute", &mut err);
    }
    let mut f = Gist::new(name);
    let mut asked: Option<Facet> = None;
    for (role, id) in roles {
        let Some(node) = m.nodes.get(id.0 as usize) else {
            bad("shape", &mut err);
            continue;
        };
        let slot = match role {
            Role::Agent => Some(Facet::Agent),
            Role::Place => Some(Facet::Place),
            Role::Time => Some(Facet::Time),
            r if Some(*r) == patient_role => Some(Facet::Patient),
            r if Some(*r) == thing_role => Some(Facet::Thing),
            Role::Topic if matches!(node, Node::Nx { start: 0, len: 0 }) => continue,
            _ => None,
        };
        let Some(slot) = slot else {
            bad("role", &mut err);
            continue;
        };
        if let Node::En(Ent::Asked) = node {
            if asked.replace(slot).is_some() {
                bad("role", &mut err);
            }
            continue;
        }
        match slot {
            Facet::Agent | Facet::Patient => match node {
                Node::En(e) => match ent_ref(e) {
                    Some(r) if slot == Facet::Agent => f.agent = r,
                    Some(r) => f.patient = r,
                    None => bad("participant", &mut err),
                },
                _ => bad("participant", &mut err),
            },
            Facet::Thing => match node_thing(node) {
                Some(t) => f.thing = t,
                None => bad("thing", &mut err),
            },
            Facet::Place => match node_place(m, node) {
                Some(p) => f.place = p,
                None => bad("place", &mut err),
            },
            Facet::Time => match node_time(node) {
                Some(t) => f.time = t,
                None => bad("time", &mut err),
            },
        }
    }
    let negative = attrs.negative;
    let mode = match (m.act, m.certainty, wants) {
        (Act::Assert, Certainty::Sure, None) => Some(if negative { Stance::Not } else { Stance::Fact }),
        (Act::Assert, Certainty::Guess, None) if !negative => Some(Stance::Maybe),
        (Act::Assert, Certainty::Sure, Some(h)) if !negative => match m.nodes.get(h.0 as usize) {
            Some(Node::En(e)) => ent_ref(e).map(Stance::Wants),
            _ => None,
        },
        (Act::AskIf, _, None) if !negative => Some(Stance::AsksIf),
        (Act::AskWh, _, None) if !negative => asked.map(Stance::Asks),
        (Act::Assert | Act::AskIf | Act::AskWh, ..) => {
            bad("certainty", &mut err);
            None
        }
        _ => {
            bad("act", &mut err);
            None
        }
    };
    match (mode, err.is_empty()) {
        (Some(mode), true) => {
            f.mode = mode;
            Ok(f)
        },
        (_, true) => Err(vec!["act"]),
        _ => Err(err),
    }
}

pub(super) fn read_wide(m: &Message) -> Result<Gist, Vec<&'static str>> {
    m.validate().map_err(|_| vec!["invalid"])?;
    if m.speaker != Ent::Speaker || m.addressee != Ent::Addressee {
        return Err(vec!["header"]);
    }
    if !matches!(
        m.act,
        Act::Assert | Act::Report | Act::Confirm | Act::Promise | Act::Offer | Act::Deny | Act::AskIf | Act::AskWh
    ) {
        return Err(vec!["act"]);
    }
    let Some(root) = m.nodes.first() else {
        return Err(vec!["shape"]);
    };
    let (ev_id, wants, op_neg) = match root {
        Node::Ev { .. } => (NodeId(0), None, false),
        Node::Op { op: Op::Wants, args } if args.len() == 2 => (args[1], Some(args[0]), false),
        Node::Op { op: Op::Believes | Op::Knows | Op::Says, args } if args.len() == 2 => (args[1], None, false),
        Node::Op { op: Op::Not, args } if args.len() == 1 => (args[0], None, true),
        _ => return Err(vec!["shape"]),
    };
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(ev_id.0 as usize) else {
        return Err(vec!["shape"]);
    };
    let mut f = Gist::new(legend::name_of(*concept));
    let has_agent_role = roles.iter().any(|(r, _)| *r == Role::Agent);
    let mut asked_facet: Option<Facet> = None;
    for &(role, id) in roles {
        if matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Asked))) && asked_facet.is_none() {
            asked_facet = Some(match role {
                Role::Agent => Facet::Agent,
                Role::Theme if !has_agent_role && f.verb == "Be" => Facet::Agent,
                Role::Patient | Role::Recipient => Facet::Patient,
                Role::Place | Role::Goal | Role::Source => Facet::Place,
                Role::Time | Role::Until => Facet::Time,
                _ => Facet::Thing,
            });
        }
    }
    let role_node = |r: Role| -> Option<&Node> {
        roles.iter().find(|(k, _)| *k == r).and_then(|(_, id)| m.nodes.get(id.0 as usize))
    };
    let pick_who = |r: Role| -> Option<Who> {
        match role_node(r)? {
            Node::En(Ent::Asked) => None,
            Node::En(e) => ent_ref(e).filter(|w| *w != Who::Unknown),
            _ => None,
        }
    };
    let pick_thing = |r: Role| -> Option<Stuff> {
        let n = role_node(r)?;
        if matches!(n, Node::En(Ent::Asked)) {
            return None;
        }
        node_thing(n).filter(|t| *t != Stuff::None)
    };
    let pick_place = |r: Role| -> Option<Site> {
        let n = role_node(r)?;
        if matches!(n, Node::En(Ent::Asked)) {
            return None;
        }
        node_place(m, n).filter(|p| *p != Site::Unknown)
    };
    let pick_time = |r: Role| -> Option<Moment> {
        let n = role_node(r)?;
        if matches!(n, Node::En(Ent::Asked)) {
            return None;
        }
        node_time(n).filter(|t| *t != Moment::Unknown)
    };
    f.agent = pick_who(Role::Agent)
        .or_else(|| {
            (!has_agent_role && role_node(Role::Theme).and_then(node_thing).is_none())
                .then(|| pick_who(Role::Theme))
                .flatten()
        })
        .unwrap_or(Who::Unknown);
    f.patient = pick_who(Role::Patient)
        .or_else(|| pick_who(Role::Recipient))
        .unwrap_or(Who::Unknown);
    f.thing = pick_thing(Role::Theme)
        .or_else(|| pick_thing(Role::Amount))
        .unwrap_or(Stuff::None);
    let schedule_state = f.verb == "Be"
        && matches!(role_node(Role::Theme), Some(Node::En(Ent::Place(_))))
        && matches!(role_node(Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if *concept == cn("Shut"));
    f.place = pick_place(Role::Place)
        .or_else(|| pick_place(Role::Goal))
        .or_else(|| pick_place(Role::Source))
        .or_else(|| (schedule_state || matches!(f.verb, "BusinessOpen" | "BusinessClose"))
            .then(|| pick_place(Role::Theme)).flatten())
        .unwrap_or(Site::Unknown);
    f.time = pick_time(Role::Time)
        .or_else(|| schedule_state.then(|| pick_time(Role::Until)).flatten())
        .unwrap_or(Moment::Unknown);
    let negative = attrs.negative ^ op_neg;
    f.mode = match m.act {
        Act::Assert | Act::Report | Act::Confirm | Act::Promise | Act::Offer => {
            if negative {
                Stance::Not
            } else if let Some(h) = wants {
                let w = match m.nodes.get(h.0 as usize) {
                    Some(Node::En(e)) => ent_ref(e).unwrap_or(Who::Unknown),
                    _ => Who::Unknown,
                };
                Stance::Wants(w)
            } else if m.certainty == Certainty::Guess {
                Stance::Maybe
            } else {
                Stance::Fact
            }
        }
        Act::Deny => Stance::Not,
        Act::AskIf => Stance::AsksIf,
        Act::AskWh => Stance::Asks(asked_facet.unwrap_or(Facet::Thing)),
        _ => return Err(vec!["act"]),
    };
    Ok(f)
}
