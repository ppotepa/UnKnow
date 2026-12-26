//! How the one who answers is: afraid, angry, sad, glad, hungry and tired, each as a state of the speaker and denied when
//! its number is under the bar (`Me`). A reserved resident who hardly knows the asker keeps them to itself.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Quality;
use lingua::mcl::{legend, Act as MAct, Certainty, Ent, Message, Node, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::{keep, Cx};
use crate::answers::me::{Matter, Me};
use crate::answers::own::Ask;
use crate::answers::Said as _;

/// The state and whether it holds, in the order they are told.
pub(super) fn states(me: &Me) -> impl Iterator<Item = (Quality, bool)> + '_ {
    use crate::answers::wellbeing::Level;
    [
        (Quality::Afraid, me.afraid()),
        (Quality::Angry, me.angry()),
        (Quality::Sad, me.sad()),
        (Quality::Happy, me.glad()),
        (Quality::Hungry, me.hungry()),
        (Quality::Tired, me.tired()),
    ].into_iter().filter(move |(state, _)| match state {
        Quality::Hungry => me.food != Level::Unknown,
        Quality::Tired => me.rest != Level::Unknown,
        _ => true,
    })
}

/// "What's wrong?": its own trouble now, a state it is in or a good it is short of, else nothing much.
fn trouble(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let bad = matches!(at(Role::Quality), Some(Node::En(Ent::Desc { concept, .. }))
        if legend::name_of(*concept) == "Trouble" || legend::concept("Bad").is_some_and(|b| lingua::mcl::dict::is_a(*concept, b)));
    if m.act != MAct::AskWh || attrs.negative || !bad || crate::answers::extra::core(m, roles) != 2 || legend::name_of(*concept) != "Be" || !matches!(at(Role::Theme), Some(Node::En(Ent::Asked))) {
        return None;
    }
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    if me.keeps(Matter::Feeling) {
        return Some(crate::answers::own::refuse_kin(a));
    }
    if let Some((quality, _)) = states(&me).find(|&(q, holds)| holds && q != Quality::Happy) {
        return Some(Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality).register(a.reg).said());
    }
    Some(match super::wants::needed(a.me, a.g, a.now) {
        Some(item) => Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(item)).register(a.reg).said(),
        None => crate::answers::news::nothing_much(a.reg),
    })
}

/// "Are you angry with me?": from the resentment held against the asker and the bond, not the mood alone.
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    if let Some(plan) = trouble(a, m) {
        return Some(plan);
    }
    if m.act != MAct::AskIf {
        return None;
    }
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let angry_asked = matches!(at(Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Angry");
    if legend::name_of(*concept) != "Feel" || !matches!(at(Role::Agent), Some(Node::En(Ent::Addressee)))
        || !matches!(at(Role::Patient), Some(Node::En(Ent::Speaker))) || !angry_asked
    {
        return None;
    }
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    // the grudge that makes the greeting cold is the anger asked about
    let resent = a.g.soc.relation_view(a.me, a.asker).map_or(0, |r| i32::from(r.resentment.0) * 100 / 65_535);
    let angry = resent >= crate::slight::COLD_RESENTMENT || (me.angry() && a.g.soc.minds.relation(a.me, a.asker).liking < 0);
    // the question said back from the other side: "you" and "me" change places
    let mut said = m.clone();
    said.act = MAct::Assert;
    said.certainty = Certainty::Sure;
    said.speaker = Ent::Speaker;
    said.addressee = Ent::Addressee;
    for node in &mut said.nodes {
        if let Node::En(e) = node {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    if let Some(Node::Ev { attrs, .. }) = said.nodes.first_mut() {
        attrs.negative = !angry;
    }
    let worded = said.validate().ok().and_then(|()| crate::speech::default_tongue().plan_of(&said, a.reg));
    Some(worded.unwrap_or_else(|| {
        Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Angry).negated(!angry).register(a.reg).said()
    }))
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    if cx.private {
        return;
    }
    for (quality, holds) in states(cx.state) {
        keep(out, Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality).negated(!holds), cx.me, cx.asker);
    }
}
