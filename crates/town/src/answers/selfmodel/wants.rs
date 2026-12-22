//! What the one who answers wants and needs now: the goods its work is short of, its hunger, the request of the board
//! it backs. The need is the one "What do you need?" tells (`needed`), so the want and the need of one thing are said
//! the same.
use kernel::{GameTime, PersonId};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::say::{Np, Say};
use world::things::Kind;

use super::{keep, Cx};
use crate::reply::{concept_of, kind_of, GOODS};
use crate::speech::Ground;

/// Whether a pledged worker of an open project needs the tool, or the one who holds the town's axe does.
fn needs_tool(me: PersonId, kind: Kind, g: &Ground) -> bool {
    if kind == Kind::Axe && crate::living::axe_holder(g.sim.world()) == Some(me) {
        return true;
    }
    g.living.is_some_and(|l| g.projects.requires_tool(me, kind, l))
}

/// Whether `me` is short of the good now: its workplace lacks it (`motive::needed_kind`), it stands hungry in an inn with
/// no food, or a project it works for asks the tool.
pub(crate) fn needs(me: PersonId, item: Concept, g: &Ground, now: GameTime) -> bool {
    crate::motive::needed_kind(me, item, g, now).is_some()
        || crate::motive::hungry_for(me, item, g).is_some()
        || kind_of(item).is_some_and(|kind| needs_tool(me, kind, g))
}

/// The good `me` needs first, in the order of the town's goods; the one told to "What do you need?".
pub(crate) fn needed(me: PersonId, g: &Ground, now: GameTime) -> Option<Concept> {
    GOODS.into_iter().filter_map(concept_of).find(|&item| needs(me, item, g, now))
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    let (me, asker) = (cx.me, cx.asker);
    let say = |pred: Concept, thing: Concept| Say::new(Act::Assert, pred).agent(Np::Speaker).thing(Np::Bare(thing));
    if let Some(item) = needed(me, cx.g, cx.now) {
        keep(out, say(Concept::Need, item), me, asker);
        keep(out, say(Concept::Want, item), me, asker);
    }
    // Hunger (`Me::hungry`) is what "Are you hungry?" answers: it wants food (a want of the act of eating is a nested event the query does not read), and needs it.
    if cx.state.hungry() {
        keep(out, say(Concept::Want, Concept::Food), me, asker);
        keep(out, say(Concept::Need, Concept::Food), me, asker);
    }
    // A request of the board it backs (`news::work_request`) is a wish for hands.
    let ask = crate::answers::news::Ask { me, asker, now: cx.now, reg: Register::Plain, g: cx.g, mentioned: &[] };
    if crate::answers::news::work_request(&ask).is_some() {
        keep(out, say(Concept::Want, Concept::Help), me, asker);
    }
}
