//! Which questions this file answers, and the cue a question gives the memory.

use super::*;

pub(super) fn static_name(c: MConcept) -> &'static str {
    legend::name_of(c)
}

pub(super) fn query(world: &world::World, me: PersonId, asker: PersonId, m: &Message) -> Option<Want> {
    want(Pair { me, asker, resolve: &|name| resolve_name(world, name) }, m)
}

/// Use the same names as the answer. A named seller could be the listener.
pub fn asks(world: &world::World, me: PersonId, asker: PersonId, m: &Message) -> bool {
    query(world, me, asker, m).is_some()
}

/// Whether this line asks for the latest question the listener remembers from the asker.
pub(crate) fn asks_last_question(world: &world::World, me: PersonId, asker: PersonId, m: &Message) -> bool {
    query(world, me, asker, m).is_some_and(|w| {
        w.shape == Shape::Line && w.event == "Ask" && w.wants == Wants::What && w.time.is_none() && w.mentions.is_empty() && !w.first
    })
}

/// Missing participant or day information cannot turn an inquiry
/// about an earlier transfer into an offer to enter one now.
pub fn past_deal(m: &Message) -> bool {
    matches!(m.act, MAct::AskIf | MAct::AskWh)
        && matches!(m.nodes.first(), Some(Node::Ev { concept, attrs, .. })
            if matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)))
            && matches!(legend::name_of(*concept), "Buy" | "Sell" | "Lend" | "Give" | "Pay"))
}

/// Whether the inquiry names someone outside the talk as a party ("Did I give Wina the bread?"), or asks for one: it is no deal
/// with the listener, and what the listener was told or saw of it may answer.
pub fn of_others(m: &Message) -> bool {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    let party = |r: Role| roles.iter().find(|(role, _)| *role == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let parties: Vec<&Node> = [Role::Agent, Role::Recipient, Role::Source].into_iter().filter_map(party).collect();
    !parties.contains(&&Node::En(Ent::Addressee)) && parties.iter().any(|n| matches!(n, Node::En(Ent::Name(_) | Ent::Person(_) | Ent::Asked)))
}

pub(super) fn when_of(now: GameTime) -> When {
    When { day: now.day() as u32, minute: (now.second_of_day() / 60) as u16 }
}

/// The kind of place a concept of the legend names, in the world's terms.
pub(super) fn kind_of(c: MConcept) -> Option<PlaceKind> {
    Some(match legend::name_of(c) {
        "Home" => PlaceKind::Home,
        "Farm" => PlaceKind::Farm,
        "Workshop" => PlaceKind::Workshop,
        "Shop" => PlaceKind::Store,
        "Inn" => PlaceKind::Tavern,
        "Shrine" => PlaceKind::Shrine,
        "Square" | "Market" => PlaceKind::Square,
        "Well" => PlaceKind::Well,
        _ => return None,
    })
}

/// The places of a kind of place.
pub(super) fn places_of(a: &Ask, kind: PlaceKind) -> Vec<PlaceId> {
    a.g.sim.world().places.iter().enumerate().filter(|(_, p)| p.kind == kind).map(|(i, _)| PlaceId(i as u32)).collect()
}

/// The cue of a question.
pub(super) fn cue_of(a: &Ask, w: &Want) -> Cue {
    // The days of a time word are those of the hour it was heard (`when::day_range`), so a question heard before
    // midnight and answered after it keeps its day. "Yesterday" on day 0 is the empty range: no day before.
    let heard_day = a.heard.day() as u32;
    let days = |t: lingua::marks::Time| super::super::when::day_range(&t, a.heard);
    let mut cue = Cue { mentions: w.mentions.iter().map(|c| legend::name_of(*c)).collect(), ..Cue::default() };
    match w.time {
        Some(Named::Today) => cue.days = Some(days(lingua::marks::Time::Today)),
        Some(Named::Yesterday) => cue.days = Some(days(lingua::marks::Time::Yesterday)),
        Some(Named::Part(lo, hi)) => {
            cue.days = Some((heard_day, heard_day));
            cue.minutes = Some((lo, hi));
        }
        None => {}
    }
    let since = a.since.map(when_of);
    let kind_places = |c: Option<MConcept>| c.and_then(kind_of).map(|k| places_of(a, k)).unwrap_or_default();
    match w.shape {
        Shape::See(who) => {
            cue.kinds = vec![Kind::Sight];
            cue.other = Some(who);
            cue.places = kind_places(w.place);
            if let Some(l) = w.at {
                cue.places = vec![PlaceId(l)];
            }
            // "Have you seen me before?": before this talk, not the sight that goes on now.
            if w.time.is_none() && w.place.is_none() && w.at.is_none() && w.wants == Wants::Whether && !w.assert {
                cue.before = since;
            }
        }
        Shape::Crowd(Crowd::Saw) => cue.kinds = vec![Kind::Sight],
        Shape::Crowd(Crowd::At) => {
            cue.kinds = vec![Kind::Sight];
            cue.places = kind_places(w.place);
        }
        Shape::Crowd(Crowd::Bought) => {
            cue.kinds = vec![Kind::Trade];
            cue.quantity = w.stated;
            cue.verb = Some("Sell");
            cue.ev = Some(memory::Ev::Did);
        }
        Shape::Encounter(other) => {
            cue.kinds = vec![Kind::Talk];
            cue.talk_pair = Some((a.me, other));
            cue.before = since;
        }
        Shape::Together => {
            cue.kinds = vec![Kind::Talk];
            cue.other = Some(a.asker);
            match w.event {
                "Quarrel" => cue.verb = Some("Quarrel"),
                "Meet" => {
                    cue.talk_pair = Some((a.me, a.asker));
                    cue.before = since;
                }
                _ => {
                    cue.talk_pair = Some((a.me, a.asker));
                    cue.verb = Some("Talk");
                    if w.time.is_none() {
                        cue.before = since;
                    }
                }
            }
        }
        Shape::Line | Shape::QuotedName => {
            cue.kinds = vec![Kind::Move];
            // What the asker said, not what this resident said in return (`memory::said`).
            cue.ev = Some(memory::Ev::Heard);
            cue.other = Some(a.asker);
            // "Ask" is a question or a request, "Tell" a statement; any other event admits every line.
            cue.verb = Some(w.event);
            if w.wants == Wants::What && w.time.is_none() && w.mentions.is_empty() && !w.first {
                cue.preferred = match w.event { "Ask" => a.last_question, "Tell" => a.last_told, _ => a.last_heard };
            }
        }
        Shape::Trade => {
            cue.kinds = vec![Kind::Trade];
            cue.quantity = w.stated;
            cue.coins = w.stated_coins;
            cue.other = Some(a.asker);
            // A sale and a gift can concern identical goods and people.
            cue.verb = Some(match w.event { "Give" => "Give", "Lend" => "Lend", _ => "Sell" });
            cue.ev = Some(if w.by_me { memory::Ev::Did } else { memory::Ev::Got });
        }
        Shape::Remember(who) => {
            cue.kinds = vec![Kind::Talk, Kind::Sight, Kind::Trade];
            cue.other = Some(who);
            cue.before = since;
        }
        Shape::SeenBy | Shape::Owe | Shape::Often(_) => {}
    }
    cue
}
