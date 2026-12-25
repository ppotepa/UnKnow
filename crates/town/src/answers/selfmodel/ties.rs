//! Kin beyond the house and what is felt for them: whether a parent lives and where, and whether one misses them.
//! The source is the resident's own beliefs of the canon (a forebear of theirs, its life or death).
use lingua::mcl::{legend, Act as MAct, Aspect, Attrs, Certainty, Ent, Message, Modality, Node, NodeId, Role, Source, Tense};
use lingua::speech_plan::SpeechPlan;
use world::canon::CanonId;

use super::kin::kin_of;
use crate::answers::me::Matter;
use crate::answers::own::{refuse_kin, Ask};
use crate::answers::me::Me;

/// The parent the house does not hold: whether they are dead, and the town they live or died in.
pub(crate) struct Elder {
    pub dead: bool,
    pub town: Option<String>,
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

fn role<'m>(m: &'m Message, roles: &[(Role, NodeId)], r: Role) -> Option<&'m Node> {
    roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id))
}

pub(crate) fn elder(a: &Ask) -> Option<Elder> {
    let canon = &a.g.sim.world().canon;
    let beliefs = || crate::answers::hush::held_of(&a.g.soc.minds, a.me).filter(|h| h.claim.beyond() && h.claim.asserts());
    let id = beliefs().find_map(|h| {
        let m = h.claim.message();
        let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
        if legend::name_of(*concept) != "Be" {
            return None;
        }
        let Some(Node::En(Ent::Canon(id))) = role(m, roles, Role::Theme) else { return None };
        let Some(Node::En(Ent::Desc { concept, of: Some(of), .. })) = role(m, roles, Role::Quality) else { return None };
        (legend::name_of(*concept) == "Parent" && node(m, *of) == Some(&Node::En(Ent::Person(a.me.0)))).then_some(*id)
    })?;
    let life = |verb: &str| beliefs().find_map(|h| {
        let m = h.claim.message();
        let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
        if legend::name_of(*concept) != verb || role(m, roles, Role::Agent) != Some(&Node::En(Ent::Canon(id))) {
            return None;
        }
        Some(match role(m, roles, Role::Place) {
            Some(Node::En(Ent::Canon(p))) => canon.entry(CanonId(*p)).and_then(|e| e.name.clone()),
            _ => None,
        })
    });
    Some(match life("Die") {
        Some(town) => Elder { dead: true, town },
        None => Elder { dead: false, town: life("Live").flatten() },
    })
}

/// A statement of one event, worded by the game's writer. `nodes` are the roles' entities in order; an entity owned
/// by the speaker is given as `(concept, true)` through `owned`.
pub(super) fn said(a: &Ask, event: &str, roles: Vec<(Role, Ent)>, owned: Option<(usize, &str)>, names: Vec<String>,
    negative: bool, past: bool) -> Option<SpeechPlan> {
    // what holds now is said with no time: "I don't pray.", not "I don't pray now."
    let attrs = Attrs { tense: past.then_some((Tense::Past, None)), aspect: None::<Aspect>, negative, modality: Modality::None };
    let mut nodes = vec![Node::Ev { concept: legend::concept(event)?, roles: Vec::new(), attrs }];
    let mut placed = Vec::new();
    for (r, e) in roles {
        placed.push((r, NodeId(u8::try_from(nodes.len()).ok()?)));
        nodes.push(Node::En(e));
    }
    if let Some((at, concept)) = owned {
        let owner = NodeId(u8::try_from(nodes.len()).ok()?);
        nodes.push(Node::En(Ent::Speaker));
        nodes[at + 1] = Node::En(Ent::Desc { concept: legend::concept(concept)?, count: None, qualities: Vec::new(), of: Some(owner), given: true });
    }
    if let Node::Ev { roles, .. } = &mut nodes[0] {
        *roles = placed;
    }
    let m = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names }.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, a.reg)
}

/// "Is your mother alive?", "Where does your family live?", "Do you miss them?".
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative || attrs.tense.is_some_and(|(t, _)| t != Tense::Now) {
        return None;
    }
    let name = legend::name_of(*concept);
    let at = |r: Role| role(m, roles, r);
    let kind_name = |n: Option<&Node>| match n {
        Some(Node::En(Ent::Desc { concept, .. })) => Some(legend::name_of(*concept)),
        _ => None,
    };
    let kin = |n: Option<&Node>| n.and_then(kin_of).is_some() || kind_name(n) == Some("Family");
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let alive_asked = m.act == MAct::AskIf && name == "Be" && matches!(kind_name(at(Role::Theme)), Some("Parent" | "Father" | "Mother"))
        && matches!(kind_name(at(Role::Quality)), Some("Alive" | "Dead"));
    let home_asked = m.act == MAct::AskWh && name == "Live" && kin(at(Role::Agent)) && at(Role::Place) == Some(&Node::En(Ent::Asked));
    // only of kin named: of others nothing is told of its own family
    let miss_asked = m.act == MAct::AskIf && name == "Miss" && at(Role::Agent) == Some(&Node::En(Ent::Addressee))
        && kin(at(Role::Patient));
    let alone_asked = m.act == MAct::AskIf && name == "Be" && at(Role::Theme) == Some(&Node::En(Ent::Addressee))
        && kind_name(at(Role::Quality)) == Some("Alone");
    if !(alive_asked || home_asked || miss_asked || alone_asked) {
        return None;
    }
    // missing somebody and being alone are feelings; the rest is plain
    if (miss_asked || alone_asked) && me.keeps(Matter::Feeling) {
        return Some(refuse_kin(a));
    }
    // alone is one with no kin in the house and nobody it counts a friend
    if alone_asked {
        let kin = a.g.sim.world().bio(a.me).is_some_and(|b| !b.kin.is_empty());
        let alone = !kin && super::kin::liked(a).is_empty();
        let q = Ent::Desc { concept: legend::concept("Alone")?, count: None, qualities: Vec::new(), of: None, given: false };
        return said(a, "Be", vec![(Role::Theme, Ent::Speaker), (Role::Quality, q)], None, Vec::new(), !alone, false);
    }
    let elder = elder(a);
    if alive_asked {
        let e = elder?;
        let dead_word = kind_name(at(Role::Quality)) == Some("Dead");
        let quality = legend::concept(if dead_word { "Dead" } else { "Alive" })?;
        let q = Ent::Desc { concept: quality, count: None, qualities: Vec::new(), of: None, given: false };
        return said(a, "Be", vec![(Role::Theme, Ent::Unknown), (Role::Quality, q)], Some((0, "Parent")), Vec::new(), e.dead != dead_word, false);
    }
    if home_asked {
        if let Some((home, _)) = crate::answers::own::family_homes(a, crate::answers::own::Household::Family).and_then(|h| h.into_iter().next()) {
            return said(a, "Live", vec![(Role::Agent, Ent::Unknown), (Role::Place, Ent::Name(0))], Some((0, "Family")), vec![home], false, false);
        }
        let e = elder?;
        let town = e.town?;
        let verb = if e.dead { "Die" } else { "Live" };
        return said(a, verb, vec![(Role::Agent, Ent::Unknown), (Role::Place, Ent::Name(0))], Some((0, "Parent")), vec![town], false, e.dead);
    }
    // one misses kin who are gone: dead, or living in another town
    let gone = elder.is_some();
    if !gone && a.g.sim.world().bio(a.me).is_none_or(|b| b.kin.is_empty()) {
        return None;
    }
    let whom = if gone { "Parent" } else { "Family" };
    said(a, "Miss", vec![(Role::Agent, Ent::Speaker), (Role::Patient, Ent::Unknown)], Some((1, whom)), Vec::new(), !gone, false)
}


/// "Do you miss them?", "What are their names?" after its family was spoken of: "them" is that family.
pub(crate) fn them_as_kin(m: &Message, before: Option<&SpeechPlan>) -> Option<Message> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).map(|(_, id)| usize::from(id.0));
    let patient = match (m.act, legend::name_of(*concept)) {
        (MAct::AskIf, "Miss" | "Like") => at(Role::Patient).or_else(|| at(Role::Theme))?,
        (MAct::AskWh, "Be") => match m.nodes.get(at(Role::Theme)?)? {
            Node::En(Ent::Desc { concept, of: Some(whose), .. }) if legend::name_of(*concept) == "Name" => usize::from(whose.0),
            _ => return None,
        },
        _ => return None,
    };
    let open = |n: &Node| match n {
        Node::En(Ent::Unknown) => true,
        Node::En(Ent::Desc { .. }) => legend::name_of(*concept) == "Miss",
        _ => false,
    };
    if !open(m.nodes.get(patient)?) {
        return None;
    }
    let kin = |n: &Node| kin_of(n).is_some() || matches!(n, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Family");
    if kin(m.nodes.get(patient)?) || !crate::line::message(before?)?.nodes.iter().any(kin) {
        return None;
    }
    let mut out = m.clone();
    out.nodes[patient] = Node::En(Ent::Desc { concept: legend::concept("Family")?, count: None, qualities: Vec::new(), of: None, given: true });
    Some(out)
}
