//! What the one who answers is afraid of: a kind of beast it holds a belief of harm by while it is uneasy
//! (`Me::uneasy`), and a kind the world's files call dangerous when its character is fearful (`Me::fearful`).
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Quality, Register};
use lingua::mcl::{edit, legend, Act as MAct, Ent, Message, Node, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use world::Stuff;
use worldgraph::{graph, Named};

use super::{keep, Cx};
use crate::answers::me::{Matter, Me};
use crate::answers::own::{refuse_kin, Ask};
use crate::answers::Said as _;

/// The weight of `danger:dangerous` in the world's files from which a kind is dangerous.
pub(crate) const DANGEROUS_AT: u8 = 60;

/// The concept of the beast of a world code (`world::social::beast`), when the language has it.
fn beast_concept(code: u8) -> Option<Concept> {
    match edit::beast(code) {
        edit::Val::Node(Node::En(Ent::Desc { concept, count: None, .. })) => lingua::concepts::from_mcl(concept),
        _ => None,
    }
}

/// How dangerous the world's files make a kind: the weight of `danger:dangerous` of its entry (`legend <Name> = <entry>`).
pub(crate) fn danger_of(kind: Concept) -> u8 {
    let g = graph();
    match g.named("legend", legend::name_of(kind.mcl())) {
        Some(Named::Concept(entry)) => g.w(entry, "danger:dangerous"),
        _ => 0,
    }
}

/// The kind of beast a held belief says harmed someone or something: a deed of the beast, or its ruin of the fields or the stores.
pub(super) fn harm_by(h: &know::Held) -> Option<u8> {
    let gist = h.claim.gist();
    let world::Who::Beast(code) = gist.agent else { return None };
    (gist.mode == world::Stance::Fact && (h.claim.gravity() > 0 || matches!(gist.thing, Stuff::Fields | Stuff::Stores))).then_some(code)
}

/// The codes of the beasts the language names, in the world's order: a code past the named ones is a counted boar.
fn beast_codes() -> impl Iterator<Item = u8> {
    (0..=u8::MAX).take_while(|&code| matches!(edit::beast(code), edit::Val::Node(Node::En(Ent::Desc { count: None, .. }))))
}

/// How dangerous the beast of a code is by the world's files.
pub(super) fn danger_of_code(code: u8) -> Option<u8> {
    beast_concept(code).map(danger_of)
}

/// The kinds it fears, in the order of the world's codes.
fn feared(a: &Ask, state: &Me) -> Vec<Concept> {
    let mut codes: Vec<u8> = Vec::new();
    if state.uneasy() {
        codes.extend(crate::answers::hush::held_of(&a.g.soc.minds, a.me).filter_map(harm_by));
    }
    if state.fearful() {
        codes.extend(beast_codes().filter(|&code| danger_of_code(code).is_some_and(|d| d >= DANGEROUS_AT)));
    }
    codes.sort_unstable();
    codes.dedup();
    codes.into_iter().filter_map(beast_concept).collect()
}

/// "What are you afraid of?": a kind it fears now, else a beast it holds a harm by, else whoever wronged it, else that
/// it is not afraid. A feeling, so the reserved keep it.
pub(super) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if m.act != MAct::AskWh || attrs.negative || legend::name_of(*concept) != "Frighten"
        || at(Role::Agent) != Some(&Node::En(Ent::Asked)) || at(Role::Patient) != Some(&Node::En(Ent::Addressee))
    {
        return None;
    }
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if me.keeps(Matter::Feeling) {
        return Some(refuse_kin(a));
    }
    let minds = &a.g.soc.minds;
    let beast = feared(a, &me).into_iter().next().or_else(|| crate::answers::hush::held_of(minds, a.me).filter_map(harm_by).find_map(beast_concept));
    let wrongdoer = || {
        crate::answers::hush::held_of(minds, a.me).filter(|h| h.claim.asserts() && h.claim.wrong() && h.claim.done_to() == Some(a.me)).find_map(|h| {
            let who = h.claim.doer().filter(|&p| p != a.me && p != a.asker)?;
            Some(a.g.sim.world().people.get(who.index())?.name.clone())
        })
    };
    let say = match beast {
        Some(kind) => fear_of(kind),
        None => match wrongdoer() {
            Some(name) => Say::new(Act::Assert, Concept::Frighten).agent(Np::Name(name)).patient(Np::Speaker),
            None => Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Afraid).negated(true),
        },
    };
    Some(say.register(a.reg).said())
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    if cx.private {
        return;
    }
    let a = Ask { me: cx.me, asker: cx.asker, now: cx.now, reg: Register::Plain, g: cx.g };
    for kind in feared(&a, cx.state) {
        keep(out, fear_of(kind), cx.me, cx.asker);
    }
}

/// "Wolves frighten me.": the legend has no event that says what one is afraid of (`Afraid` is a quality, `Fear` a feeling,
/// and `Be` takes no object), so the fear of a kind is said by the kind that frightens.
fn fear_of(kind: Concept) -> Say {
    Say::new(Act::Assert, Concept::Frighten).agent(Np::Bare(kind)).patient(Np::Speaker)
}
