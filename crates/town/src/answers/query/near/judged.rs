//! What one thinks of a place one knows by being there: how quiet it is, by how many have their hours at it, and how its food is, by
//! whether one serves it or takes one's meals there.
use super::*;
use lingua::mcl::legend;
use lingua::say::Arg;
use world::Activity;

/// From this many people at once a place is no quiet one.
const COMPANY: usize = 4;

/// The place a participant of the question names, when the one asked knows it.
fn place_of(q: &Query, question: &Message, e: &Ent, reg: Register) -> Option<kernel::PlaceId> {
    let arg = match e {
        Ent::Name(n) => Arg::Name(question.names.get(usize::from(*n))?.clone()),
        Ent::Place(p) => return Some(kernel::PlaceId(*p)),
        Ent::Desc { concept, of: None, .. } if legend::get(*concept).is_some_and(|c| c.class == legend::Class::Place) =>
            Arg::Thing { concept: lingua::concepts::from_mcl(*concept)?, det: lingua::marks::Det::The, referent: None },
        _ => return None,
    };
    super::super::super::place::meant(&super::super::super::place::Ask { me: q.me, asker: q.asker, now: q.now, reg, g: q.g }, &arg)
}

/// The statement for a question of what a place, or its food, is like; none of a place one is never at.
pub(super) fn of_a_place(q: &Query, question: &Message, reg: Register) -> Option<SpeechPlan> {
    let (concept, roles, attrs) = event(question)?;
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| match node(question, *id) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    });
    let kind = |r: Role| match at(r) {
        Some(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(legend::name_of(*concept)),
        _ => None,
    };
    if legend::name_of(concept) != "Be" || attrs.negative || tense(attrs) != Tense::Now {
        return None;
    }
    let world = q.g.sim.world();
    let person = world.people.get(q.me.index())?;
    let (certainty, quality, negative) = match question.act {
        MAct::AskIf if kind(Role::Quality) == Some("Quiet") => {
            let place = place_of(q, question, at(Role::Theme)?, reg)?;
            if !person.routine.iter().any(|s| s.place == place) {
                return None;
            }
            let (from, to) = super::super::super::plans::part_of(question).unwrap_or((420, 1260));
            let there = world.people.iter().filter(|p| super::super::super::plans::longest(p, (from, to)).is_some_and(|(_, x)| x == place)
                || p.routine.iter().any(|s| s.place == place && s.activity != Activity::Sleep && (from..to).contains(&s.minute))).count();
            (MCertainty::Sure, "Quiet", there >= COMPANY)
        }
        MAct::AskWh if at(Role::Quality) == Some(&Ent::Asked) => {
            let (food, _) = super::super::super::restated::kind_of(at(Role::Theme)?)?;
            if !worldgraph::graph().under(food, "food") {
                return None;
            }
            let place = place_of(q, question, at(Role::Place)?, reg)?;
            let serves = person.work == place;
            let eats = person.routine.iter().any(|s| s.place == place && s.activity == Activity::Meal);
            if !(serves || eats) {
                return None;
            }
            (if serves { MCertainty::Sure } else { MCertainty::Think }, "Good", false)
        }
        _ => return None,
    };
    let mut m = question.clone();
    m.act = MAct::Assert;
    m.certainty = certainty;
    let good = Ent::Desc { concept: legend::concept(quality)?, count: None, qualities: Vec::new(), of: None, given: false };
    let id = roles.iter().find(|(r, _)| *r == Role::Quality)?.1;
    *m.nodes.get_mut(usize::from(id.0))? = Node::En(good);
    if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
        attrs.negative = negative;
    }
    let m = m.canonical();
    m.validate().ok()?;
    let tongue = crate::speech::default_tongue();
    tongue.plan_of(&m, reg).filter(|p| tongue.preserves_plan(&m, p))
}
