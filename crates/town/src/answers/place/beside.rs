//! "What is near the well?": the nearest other place the one asked knows.
use super::*;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, Role};

pub(crate) fn beside(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let near = matches!(at(Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Near");
    let what = near && matches!(at(Role::Theme), Some(Node::En(Ent::Asked)));
    if m.act != MAct::AskWh || legend::name_of(*concept) != "Be" || !what {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept: kind, .. })) = at(Role::Place) else { return None };
    let world = a.g.sim.world();
    let asked = Arg::Thing { concept: lingua::concepts::from_mcl(*kind)?, det: Det::The, referent: None };
    let anchor = world.places.get(meant(a, &asked)?.index())?;
    let other = known_places(a).into_iter().filter_map(|id| world.places.get(id.index()))
        .filter(|p| p.id != anchor.id && !matches!(p.kind, PlaceKind::Home | PlaceKind::Farm) && dist(p.entry, anchor.entry) <= NEAR)
        .min_by_key(|p| (dist(p.entry, anchor.entry), p.id))?;
    let line = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 quality:n3 t:now a:state | n1 En name:0 | n2 En L{} | n3 En D Near | names Place", anchor.id.0);
    let mut said = Message::parse(&line).ok()?;
    *said.names.first_mut()? = other.name.clone();
    crate::speech::default_tongue().plan_of(&said, a.reg)
}

/// "Which way is north?": a place the one asked knows that lies that way, said with its bearing.
pub(crate) fn toward(a: &Ask, m: &Message) -> Option<lingua::response::Response> {
    use lingua::response::{Range, Response};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if attrs.negative || crate::answers::extra::core(m, roles) != 2 || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) || m.act != MAct::AskWh || legend::name_of(*concept) != "Be" || at(Role::Place) != Some(&Node::En(Ent::Asked)) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept: way, .. })) = at(Role::Theme) else { return None };
    // the map's y grows to the south
    let (ux, uy) = match legend::name_of(*way) {
        "North" => (0, -1),
        "South" => (0, 1),
        "East" => (1, 0),
        "West" => (-1, 0),
        _ => return None,
    };
    let world = a.g.sim.world();
    let from = super::routes::origin(a, false)?;
    let best = known_places(a).into_iter().filter_map(|id| world.places.get(id.index()))
        .filter(|p| public(p.kind) && from.1 != Some(p.id))
        .map(|p| (super::routes::bearing(p, from), p))
        .filter(|(r, _)| r.dx * ux + r.dy * uy > 0)
        // the straightest that way, then the nearest
        .min_by_key(|(r, p)| ((r.dx * uy - r.dy * ux).abs() * 2 > r.dx * ux + r.dy * uy, r.dx.abs().max(r.dy.abs()), p.id))?;
    let (r, p) = best;
    let tiles = r.dx.abs().max(r.dy.abs());
    let range = if tiles <= NEAR { Range::Near } else if tiles <= WALK { Range::Walk } else { Range::Far };
    let destination = crate::concepts::eng_of_place_kind(p.kind);
    Some(Response::Route { query: lingua::asked::Route::Location, destination, id: r.id.0, name: r.name, dx: r.dx, dy: r.dy, range })
}
