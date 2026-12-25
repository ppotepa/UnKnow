//! Years, housemates and relatives.

use super::*;
use crate::answers::selfmodel::kin::kin_word_for;

/// "I've lived in the town for 12 years.": whole years since they came to the town (`world::Bio::years_here`), the
/// message the reader gives "How long have you lived here?" with the years in its amount, in the present perfect.
pub(crate) fn years(a: &Ask) -> Option<SpeechPlan> {
    years_of(a, "Live")
}

/// "I've worked in the town for 9 years.": the years at the trade (`world::Bio::years_in_trade`). One who was at it before
/// they came does not say where.
pub(crate) fn years_worked(a: &Ask) -> Option<SpeechPlan> {
    years_of(a, "Labour")
}

fn years_of(a: &Ask, event: &str) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Act as MAct, Aspect, Attrs, Certainty, Ent, Message, Modality, Node, NodeId, Role, Source, Tense};
    let bio = a.g.sim.world().bio(a.me)?;
    let working = event == "Labour";
    let n = if working { bio.years_in_trade } else { bio.years_here };
    if working && n == 0 {
        return None;
    }
    let in_town = n <= bio.years_here;
    let desc = |name: &str, given: bool| legend::concept(name).map(|c| Node::En(Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given }));
    let attrs = Attrs { tense: Some((Tense::Now, None)), aspect: Some(Aspect::Done), negative: false, modality: Modality::None };
    let amount = Node::Nu { n: u32::from(n), coins: false };
    let mut said = vec![(Role::Agent, Node::En(Ent::Speaker))];
    if in_town {
        said.push((Role::Place, desc("Town", true)?));
    }
    said.push((Role::Time, desc("Duration", false)?));
    said.push((Role::Amount, amount));
    let roles: Vec<_> = said.iter().enumerate().map(|(k, (role, _))| (*role, NodeId(k as u8 + 1))).collect();
    let m = Message {
        act: MAct::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::Sure,
        source: Source::None,
        nodes: std::iter::once(Node::Ev { concept: legend::concept(event)?, roles, attrs }).chain(said.into_iter().map(|(_, node)| node)).collect(),
        names: Vec::new(),
    };
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, a.reg)
}

/// A housemate list comes from actual occupants of the one's home, separately from biological kin.
/// The order follows the world's stable resident order.
pub fn housemates(a: &Ask) -> Option<Vec<String>> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    Some(world.people.iter().filter(|o| o.home == p.home && o.id != p.id).map(|o| o.name.clone()).collect())
}

pub(super) struct Relative {
    name: String,
    home: (String, u32),
    door: world::Pos,
}

pub(super) fn relatives(a: &Ask, q: Household) -> Option<Vec<Relative>> {
    let world = a.g.sim.world();
    let bio = world.bio(a.me)?;
    let mut relatives = Vec::new();
    for (relative, kind) in &bio.kin {
        let included = match q {
            Household::Spouse => *kind == Kin::Spouse,
            Household::Children => *kind == Kin::Child,
            Household::Family => true,
        };
        if !included {
            continue;
        }
        let relative = world.people.get(relative.index())?;
        let home = world.places.get(relative.home.index())?;
        relatives.push(Relative {
            name: relative.name.clone(), home: (home.name.clone(), home.id.0), door: home.entry,
        });
    }
    Some(relatives)
}

/// Names of the speaker's known spouse, children, or family, sorted by name. `Some(empty)` means
/// the personal record is known and has no relatives in this scope.
pub fn relative_names(a: &Ask, q: Household) -> Option<Vec<String>> {
    let mut names: Vec<_> = relatives(a, q)?.into_iter().map(|person| person.name).collect();
    names.sort_unstable();
    names.dedup();
    Some(names)
}

/// Distinct homes of the speaker's known spouse, children, or family, sorted by name. `Some(empty)`
/// means the personal record is known and has no relatives in this scope.
pub fn family_homes(a: &Ask, q: Household) -> Option<Vec<(String, u32)>> {
    let mut homes: Vec<_> = relatives(a, q)?.into_iter().map(|person| person.home).collect();
    homes.sort_unstable();
    homes.dedup();
    Some(homes)
}

/// The closest recorded relative's home, measured from the asker's tile.
/// Kin need not live together, or be at home right now.
pub(crate) fn family_distance(a: &Ask, q: Household) -> Option<i32> {
    let asker = a.g.stands.iter().find(|s| s.who == a.asker)?;
    relatives(a, q)?.iter().map(|person| super::super::place::dist(asker.tile(), person.door)).min()
}

/// Kin questions are answered from `Bio::kin`, not inferred from housemates.
pub fn household(a: &Ask, q: Household) -> Option<SpeechPlan> {
    let Some(bio) = a.g.sim.world().bio(a.me) else {
        return Some(refuse_kin(a));
    };
    let has = |kind| bio.kin.iter().any(|&(_, kin)| kin == kind);
    // "Are you married?" keeps the neutral word, which is said as the state ("I am married.").
    let word = |kind| kin_word_for(a.g.sim.world(), kind, bio.kin.iter().filter(|(_, kin)| *kin == kind).map(|(p, _)| *p));
    let have = || Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).register(a.reg);
    Some(match q {
        Household::Spouse => have().thing(Np::A(Concept::Spouse)).negated(!has(Kin::Spouse)).said(),
        Household::Children => {
            if has(Kin::Child) {
                have().thing(Np::A(word(Kin::Child))).said()
            } else {
                have().thing(Np::Bare(Concept::Child)).no().said()
            }
        }
        Household::Family => {
            if has(Kin::Child) {
                have().thing(Np::A(word(Kin::Child))).said()
            } else if has(Kin::Spouse) {
                have().thing(Np::A(word(Kin::Spouse))).said()
            } else if has(Kin::Parent) {
                have().thing(Np::A(word(Kin::Parent))).said()
            } else if has(Kin::Sibling) {
                have().thing(Np::A(word(Kin::Sibling))).said()
            } else if let Some(elder) = crate::answers::selfmodel::ties::elder(a) {
                let had = have().thing(Np::A(Concept::Parent));
                if elder.dead { had.verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None).said() } else { had.said() }
            } else {
                no_family(a.reg)?
            }
        }
    })
}
