//! Questions about what the asker told, and the speaker's own name.

use crate::answers::Said as _;
use super::*;

/// "Where am I from?", "What do I do?", "Do you remember what I do?" from one who told it, by the message of the line:
/// the reader takes the first as a question of who or of where, and the last as a question of remembering.
pub(super) fn own_told_asked(a: &mut Arm) -> Option<Out> {
    use crate::player_facts::Kind;
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    if let Some(out) = about_asked(a) {
        return Some(out);
    }
    if let Some(out) = sought_asked(a) {
        return Some(out);
    }
    let message = a.message.as_ref().filter(|m| m.act == MAct::AskWh)?;
    let Some(Node::Ev { concept, roles, .. }) = message.nodes.first() else { return None };
    let is = |role: Role, ent: Ent| roles.iter().any(|(r, id)| *r == role && message.nodes.get(usize::from(id.0)) == Some(&Node::En(ent.clone())));
    let told = |kind| a.tr.facts.iter().any(|f| f.said.kind == kind);
    match legend::name_of(*concept) {
        "Come" | "Live" if is(Role::Agent, Ent::Speaker) && (is(Role::Source, Ent::Asked) || is(Role::Place, Ent::Asked)) && a.tr.facts.iter().any(|f| crate::player_facts::of_origin(f) || f.said.kind == Kind::Arrival) => Some(origin_asked(a)),
        "Do" if !of_the_past(message) && is(Role::Agent, Ent::Speaker) && is(Role::Theme, Ent::Asked) && told(Kind::Trade) => Some(living_asked(a)),
        _ => None,
    }
}

/// "Where is my sister?", and "Where should I look?" after a search was told: what is not known is where the one sought is.
fn sought_asked(a: &mut Arm) -> Option<Out> {
    use crate::player_facts::Kind;
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let m = a.message.as_ref().filter(|m| m.act == MAct::AskWh)?;
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if !matches!(at(Role::Place), Some(Node::En(Ent::Asked))) {
        return None;
    }
    let sought = match legend::name_of(*concept) {
        "Be" => match at(Role::Theme) {
            Some(Node::En(Ent::Desc { concept, of: Some(o), .. })) if m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Speaker)) => *concept,
            _ => return None,
        },
        "Look" if at(Role::Theme).is_none() && matches!(at(Role::Agent), Some(Node::En(Ent::Speaker))) => a.tr.facts.iter()
            .filter(|f| f.said.kind == Kind::Purpose && f.said.concept.is_some())
            .max_by_key(|f| f.acquired)?
            .said.concept?.mcl(),
        _ => return None,
    };
    // only a person is someone's to be looked for this way
    if !matches!(legend::get(sought).map(|e| e.class), Some(legend::Class::Person)) {
        return None;
    }
    let Arm { reg, slow, .. } = *a;
    let said = lingua::say::Say::new(Act::Assert, Concept::Know).agent(lingua::say::Np::Speaker)
        .thing(lingua::say::Np::The(lingua::concepts::from_mcl(sought)?)).owner(lingua::say::Np::Addressee).negated(true).register(reg);
    let said = SpeechPlan { certainty: Certainty::DontKnow, ..said.plan() };
    resting_on(a.tr, crate::basis::Basis::Inferred("nothing-held"));
    Some(Some((said, None, 3 + slow)))
}

/// Questions about the one asked that the reader gives in other shapes than the older arms take, by the message of the
/// line: "Where are you from?" (read as a question of who), "Do you have a name?", "Name?" and "You are?".
pub(super) fn itself(a: &mut Arm) -> Option<Out> {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let message = a.message.as_ref()?;
    let Some(Node::Ev { concept, roles, .. }) = message.nodes.first() else { return None };
    let of = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| message.nodes.get(usize::from(id.0)));
    let you = |role: Role| of(role) == Some(&Node::En(Ent::Addressee));
    let mine = |role: Role, kind: &str| matches!(of(role), Some(Node::En(Ent::Desc { concept, of: Some(o), .. })) if legend::name_of(*concept) == kind && message.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Speaker)));
    match legend::name_of(*concept) {
        // "Do you know my name?", "Do you remember my name?"
        "Know" | "Remember" if a.tr.organic && message.act == MAct::AskIf && you(Role::Agent) && (mine(Role::Topic, "Name") || mine(Role::Theme, "Name")) => Some(name_known_asked(a)),
        // "Do you know me?"
        "Know" if a.tr.organic && message.act == MAct::AskIf && roles.len() == 2 && you(Role::Agent) && of(Role::Topic) == Some(&Node::En(Ent::Speaker))
            && matches!(message.nodes.first(), Some(Node::Ev { attrs, .. }) if !attrs.negative && attrs.modality == lingua::mcl::Modality::None && matches!(attrs.tense, Some((lingua::mcl::Tense::Now, _)))) => Some(met_asked(a)),
        // "Who am I?"
        "Be" if a.tr.organic && message.act == MAct::AskWh && of(Role::Theme) == Some(&Node::En(Ent::Asked)) && of(Role::Quality) == Some(&Node::En(Ent::Speaker)) => who_asked(a),
        // "Do I have a brother?" from one who told of one.
        // "Is Bedre married?": whether a person named has a family is not known, said as it is of "he".
        "Have" if message.act == MAct::AskIf && matches!(of(Role::Agent), Some(Node::En(Ent::Name(_))))
            && matches!(of(Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Family") =>
        {
            let Arm { reg, slow, .. } = *a;
            resting_on(a.tr, crate::basis::Basis::Inferred("nothing-held"));
            Some(Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow)))
        }
        "Have" if message.act == MAct::AskIf && of(Role::Agent) == Some(&Node::En(Ent::Speaker)) => {
            let theme = of(Role::Theme)?.clone();
            kin_asked(a, &theme)
        }
        "Come" if message.act == MAct::AskWh && you(Role::Agent) && of(Role::Source) == Some(&Node::En(Ent::Asked)) => {
            let Arm { me, asker, g, now, reg, slow, tr, c, .. } = *a;
            let ask = answers::own::Ask { me, asker, now, reg, g, intent: tr.intent && asker.index() >= g.sim.bodies().len() };
            let mut said = answers::own::reply(&ask, Act::AskWh(Wh::Where), c?)?;
            said.register = direct(reg);
            resting_on(tr, crate::basis::Basis::SelfModel);
            Some(Some((said, None, 3 + slow)))
        }
        // "What is the smith's name?" asked of the smith is its own name; of another it knows, that one's
        "Be" if message.act == MAct::AskWh && of(Role::Quality) == Some(&Node::En(Ent::Asked)) => {
            if matches!(message.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)))) {
                return None;
            }
            let Some(Node::En(Ent::Desc { concept, of: Some(owner), .. })) = of(Role::Theme) else { return None };
            if legend::name_of(*concept) != "Name" { return None; }
            let Some(Node::En(Ent::Desc { concept: trade, .. })) = message.nodes.get(usize::from(owner.0)) else { return None };
            let trades = crate::concepts::trades_of_mcl(*trade);
            let people = &a.g.sim.world().people;
            if people.get(a.me.index()).is_some_and(|p| trades.contains(&p.trade.as_str())) {
                return Some(your_name_asked(a));
            }
            let known = people.iter().find(|p| p.id != a.me && trades.contains(&p.trade.as_str()) && a.g.soc.minds.relation(a.me, p.id).familiarity > 0)?;
            let said = Say::new(Act::Assert, Concept::Be).agent(Np::Name(known.name.clone())).thing(Np::The(lingua::concepts::from_mcl(*trade)?)).register(direct(a.reg));
            resting_on(a.tr, crate::basis::Basis::World("town"));
            Some(Some((answers::Said::said(said), None, 2 + a.slow)))
        }
        "Have" if message.act == MAct::AskIf && you(Role::Agent)
            && matches!(of(Role::Theme), Some(Node::En(Ent::Desc { concept, of: None, .. })) if legend::name_of(*concept) == "Name") => Some(your_name_asked(a)),
        "Be" if message.act == MAct::AskIf && you(Role::Theme) && roles.len() == 2 && of(Role::Quality) == Some(&Node::En(Ent::Unknown)) && a.utt.content.as_ref().is_some_and(|c| c.quality.is_none() && c.thing == Arg::None && c.place == Arg::None) => Some(your_name_asked(a)),
        // "Are you Wina?" after a greeting is read as being that name: the own name answers it.
        "Be" if message.act == MAct::AskIf && you(Role::Theme) && matches!(of(Role::Quality), Some(Node::En(Ent::Name(_)))) => Some(your_name_asked(a)),
        // "Who are your neighbours?": whoever lives in the nearest home that is not one's own, by the doors of the two.
        // "What do you know about me?": the reader keeps "me" in the clause, not in the message.
        "Know" if message.act == MAct::AskWh && a.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Addressee && c.patient == Arg::Speaker) => me_asked(a),
        // "What did I tell you about myself?": the telling asked after is of the teller.
        "Tell" if message.act == MAct::AskWh && of(Role::Agent) == Some(&Node::En(Ent::Speaker))
            && of(Role::Theme) == Some(&Node::En(Ent::Asked)) && of(Role::Topic) == Some(&Node::En(Ent::Speaker)) => me_asked(a),
        "Have" if message.act == MAct::AskWh && matches!(of(Role::Agent), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Neighbour") => neighbour_asked(a),
        _ => None,
    }
}

/// "You have a brother." when the asker told of that relative; else none, and the older arms answer.
fn kin_asked(a: &mut Arm, theme: &lingua::mcl::Node) -> Option<Out> {
    use lingua::mcl::{Ent, Node};
    let Node::En(Ent::Desc { concept, .. }) = theme else { return None };
    let kin = lingua::concepts::from_mcl(*concept)?;
    let Arm { asker, reg, slow, tr, .. } = *a;
    let fact = tr.facts.iter().find(|f| f.said.kind == crate::player_facts::Kind::Kin && f.said.concept == Some(kin) && f.said.text.is_empty() && f.percent >= 30)?;
    let said = answers::Said::said(Say::new(Act::Assert, Concept::Have).agent(Np::Addressee).thing(Np::A(fact.said.concept?)).register(direct(reg)));
    told_ground(tr, &said, asker);
    Some(Some((said, None, 2 + slow)))
}

/// "Where does my brother live?": the clause told of someone or something of the asker's, said back.
fn about_asked(a: &mut Arm) -> Option<Out> {
    use crate::player_facts::Kind;
    use lingua::mcl::{Act as MAct, Ent, Message, Node, NodeId, Role};
    let Arm { asker, reg, slow, tr, message, .. } = *a;
    let q = message.as_ref().filter(|m| matches!(m.act, MAct::AskWh | MAct::AskIf))?;
    let Some(Node::Ev { concept: qc, roles: qroles, .. }) = q.nodes.first() else { return None };
    let mine = |m: &Message, roles: &[(Role, NodeId)]| roles.iter().find_map(|(r, id)| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Desc { concept, of: Some(o), .. })) if m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Speaker)) => Some((*r, *concept)),
        _ => None,
    });
    let asked = mine(q, qroles)?;
    let mut held: Vec<&crate::player_facts::Fact> = tr.facts.iter().filter(|f| f.said.kind == Kind::About && f.percent >= 30).collect();
    held.sort_by(|x, y| y.acquired.0.cmp(&x.acquired.0));
    let fact = held.into_iter().find(|f| crate::player_facts::clause_message(&f.said).is_some_and(|m| match m.nodes.first() {
        Some(Node::Ev { concept, roles, .. }) => concept == qc && mine(&m, roles).is_some_and(|(r, k)| k == asked.1
                // of "be", what is mine stands on either side: "the smith is my friend" answers "who is my friend"
                && (r == asked.0 || lingua::mcl::legend::name_of(*qc) == "Be" && matches!((r, asked.0), (Role::Quality, Role::Theme) | (Role::Theme, Role::Quality))))
            && qroles.iter().all(|(r, id)| q.nodes.get(usize::from(id.0)) != Some(&Node::En(Ent::Asked)) || roles.iter().any(|(x, _)| x == r)),
        _ => false,
    }))?;
    let said = crate::player_facts::said_back(&fact.said, direct(reg))?;
    told_ground(tr, &said, asker);
    Some(Some((said, None, 2 + slow)))
}

/// Whether a question is of the past.
fn of_the_past(m: &lingua::mcl::Message) -> bool {
    matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))))
}

/// A question of a past deed of the asker, with any verb, that the query over what is held did not answer: the
/// not-knowing names the deed and the slot asked. None for any other line.
pub(super) fn deed_not_held(a: &mut Arm) -> Option<Out> {
    use lingua::mcl::{Act as MAct, Ent, Node, Role};
    let Arm { reg, slow, tr, .. } = *a;
    let message = a.message.as_ref().filter(|m| tr.organic && of_the_past(m))?;
    let act = match message.act {
        MAct::AskIf => Act::AskIf,
        MAct::AskWh => Act::AskWh(Wh::What),
        _ => return None,
    };
    let Some(Node::Ev { concept, roles, .. }) = message.nodes.first() else { return None };
    let at = |id: &lingua::mcl::NodeId| message.nodes.get(usize::from(id.0));
    if lingua::mcl::implied::is_state(*concept) || !roles.iter().any(|(r, id)| *r == Role::Agent && at(id) == Some(&Node::En(Ent::Speaker))) {
        return None;
    }
    let deed = lingua::concepts::from_mcl(*concept)?;
    let asked = roles.iter().find(|(_, id)| at(id) == Some(&Node::En(Ent::Asked))).map(|(r, _)| *r);
    let thing = roles.iter().filter(|(r, _)| matches!(r, Role::Theme | Role::Patient)).find_map(|(r, id)| match at(id) {
        Some(Node::En(Ent::Desc { concept, .. })) => lingua::concepts::from_mcl(*concept).map(|c| (*r, c)),
        _ => None,
    });
    Some(Some((not_done(deed, act, asked, thing, reg), None, 2 + slow)))
}

/// What was told of the asker: the name, the work, the origin and the clauses kept; none when nothing was.
fn me_asked(a: &mut Arm) -> Option<Out> {
    use crate::player_facts::Kind;
    let Arm { asker, reg, slow, tr, .. } = *a;
    let unknown = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let told = [(Kind::Name, told_name(tr.facts, reg, unknown)), (Kind::Trade, told_trade(tr.facts, reg, unknown)), (Kind::Origin, told_origin(tr.facts, reg, unknown))]
        .into_iter().filter(|(kind, said)| held(tr.facts, *kind).is_some() && said.certainty != Certainty::DontKnow).map(|(_, said)| said);
    let clauses = tr.facts.iter().filter(|f| f.percent >= 30 && matches!(f.said.kind, Kind::About | Kind::Deed))
        .filter_map(|f| crate::player_facts::said_back(&f.said, direct(reg)));
    let mut told = told.chain(clauses);
    let first = told.next()?;
    told_ground(tr, &first, asker);
    if let Some(out) = tr.beside {
        let more: Vec<_> = told.map(|plan| (plan, crate::basis::Basis::Told(asker))).collect();
        if !more.is_empty() {
            out.borrow_mut().get_or_insert_with(Default::default).more = more;
        }
    }
    Some(Some((first, None, 2 + slow)))
}

/// "Do you know me?": no to a stranger; yes to one met before, with the name it told.
fn met_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    let told = held(tr.facts, crate::player_facts::Kind::Name).is_some();
    if !told && g.soc.minds.relation(me, asker).familiarity == 0 {
        resting_on(tr, crate::basis::Basis::Inferred("nothing-held"));
        let say = lingua::say::Say::new(Act::Assert, Concept::Know).agent(lingua::say::Np::Speaker).patient(lingua::say::Np::Addressee).negated(true);
        return Some((say.register(reg).plan(), None, 2 + slow));
    }
    resting_on(tr, crate::basis::Basis::SelfModel);
    if let Some(out) = tr.beside.filter(|_| told) {
        let name = told_name(tr.facts, reg, |reg| not_told(Concept::Name, reg));
        out.borrow_mut().get_or_insert_with(Default::default).more.push((name, crate::basis::Basis::Told(asker)));
    }
    Some((lingua::say::Say::bare(Act::Accept).certainty(Certainty::Sure).register(Register::Plain).said(), None, 2 + slow))
}

/// "Who am I?": what was told of the asker; with nothing told, the name is what is not known.
fn who_asked(a: &mut Arm) -> Option<Out> {
    if let Some(out) = me_asked(a) {
        return Some(out);
    }
    let Arm { asker, reg, slow, tr, .. } = *a;
    let said = told_name(tr.facts, reg, |reg| not_told(Concept::Name, reg));
    name_ground(tr, &said, asker);
    Some(Some((said, None, 2 + slow)))
}

/// What was told rests on the telling; a slot nobody filled rests on nothing.
fn slot_ground(tr: &Trade, said: &SpeechPlan, asker: PersonId) {
    if said.certainty == Certainty::DontKnow {
        resting_on(tr, crate::basis::Basis::Inferred("nothing-held"));
    } else {
        told_ground(tr, said, asker);
    }
}

/// A name held rests on the telling; one not held on nothing.
fn name_ground(tr: &Trade, said: &SpeechPlan, asker: PersonId) {
    if held(tr.facts, crate::player_facts::Kind::Name).is_some() {
        told_ground(tr, said, asker);
    } else {
        resting_on(tr, crate::basis::Basis::Inferred("nothing-held"));
    }
}

fn neighbour_asked(a: &mut Arm) -> Option<Out> {
    let Arm { me, g, reg, slow, tr, .. } = *a;
    let world = g.sim.world();
    let mine = world.people.get(me.index())?.home;
    let door = world.place(mine).entry;
    let (who, _) = world.people.iter().filter(|p| p.home != mine).map(|p| {
        let at = world.place(p.home).entry;
        (p, (at.x - door.x).abs().max((at.y - door.y).abs()))
    }).min_by_key(|(p, far)| (*far, p.id.0))?;
    let said = Say::new(Act::Assert, Concept::Be).agent(Np::Name(who.name.clone())).thing(Np::Det(Concept::Neighbour, lingua::marks::Det::My, None)).register(direct(reg));
    resting_on(tr, crate::basis::Basis::SelfModel);
    Some(Some((answers::Said::said(said), None, 3 + slow)))
}

pub(super) fn facts_group(a: &mut Arm) -> Option<Out> {
    let Arm { tr, c, utt, .. } = *a;
    match utt.act {
        // "What is my name?": from what the asker told this resident (PlayerFacts or wide memory), never invented.
        Act::AskWh(Wh::What | Wh::Who) if tr.organic && c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Speaker) => Some(name_asked(a)),
        // "What do I do for a living?": the trade the asker told.
        Act::AskWh(Wh::What) if tr.organic && !a.message.as_ref().is_some_and(of_the_past) && !a.message.as_ref().is_some_and(of_what_can)
            && !a.message.as_ref().is_some_and(|m| matches!(m.nodes.first(), Some(lingua::mcl::Node::Op { .. })))
            && c.is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Speaker && c.thing == Arg::Asked) => Some(living_asked(a)),
        // "Where am I from?", "Where do I come from?": the origin the asker told (decision 307).
        Act::AskWh(Wh::Where) if tr.organic && c.is_some_and(|c| matches!(c.pred, Concept::Come | Concept::Live) && c.agent == Arg::Speaker) => Some(origin_asked(a)),
        // "Why am I here?": the purpose the asker told.
        Act::AskWh(Wh::Why) if tr.organic && c.is_some_and(|c| c.pred == Concept::Be && c.agent == Arg::Speaker) => Some(purpose_asked(a)),
        // "How old am I?": the age the asker told.
        Act::AskWh(Wh::HowMany) if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { concept: Concept::Year, .. })) => Some(age_asked(a)),
        Act::Thank | Act::Apologize => Some(thanks_returned(a)),
        Act::AskWh(Wh::What | Wh::Who) if c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Addressee) => Some(your_name_asked(a)),
        _ => None,
    }
}

pub(super) fn name_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let dont_know = |reg| not_told(Concept::Name, reg);
    if tr.wide_memory {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 2 + slow));
        }
    }
    let said = told_name(tr.facts, reg, dont_know);
    name_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn name_known_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let dont_know = |reg| not_told(Concept::Name, reg);
    if tr.wide_memory {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 2 + slow));
        }
    }
    let said = told_name(tr.facts, reg, dont_know);
    name_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn living_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let dont_know = |reg| not_told(Concept::Job, reg);
    // What was told of their work answers: the older records hold the trades told before it.
    if tr.wide_memory && held(tr.facts, crate::player_facts::Kind::Trade).is_none() {
        let own = |p: &SpeechPlan| p.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Addressee);
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))).filter(own) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 2 + slow));
        }
    }
    let said = told_trade(tr.facts, reg, dont_know);
    slot_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn origin_asked(a: &mut Arm) -> Out {
    let Arm { asker, reg, slow, tr, .. } = *a;
    // Nothing told: a plain not-knowing; naming the slot would say "your house" of where someone is from.
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let said = told_origin(tr.facts, reg, dont_know);
    slot_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn purpose_asked(a: &mut Arm) -> Out {
    let Arm { asker, reg, slow, tr, .. } = *a;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let said = told_purpose(tr.facts, reg, dont_know);
    slot_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn age_asked(a: &mut Arm) -> Out {
    let Arm { asker, reg, slow, tr, .. } = *a;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let said = told_age(tr.facts, reg, dont_know);
    slot_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn thanks_returned(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    Some((sure(Act::Accept, None), None, 1 + slow))
}

pub(super) fn your_name_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, w, utt, .. } = *a;
    let rel = g.soc.minds.relation(me, asker);
    let who = g.sim.world().people.get(me.index())?;
    resting_on(tr, crate::basis::Basis::SelfModel);
    let sociable = u32::from(who.temperament.sociability.0) * 100 / 65_535 >= 35;
    // One it has met and exchanged names with is told again, however guarded it is now.
    let tells = rel.familiarity >= 10 || (w >= 45 && sociable);
    // "Who are you?" (with `peel`): the trade or the workplace first, always; then the name, or why not, beside it.
    if let (true, true, Act::AskWh(Wh::Who), Some(out)) = (tr.peel, tr.intent, utt.act, tr.beside) {
        let first = answers::own::trade(&answers::own::Ask { me, asker, now, reg: direct(reg), g, intent: true });
        let second = if tells {
            let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
            answers::Said::said(said)
        } else {
            decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
            if tr.organic {
                answers::own::refusal(&answers::own::Ask { me, asker, now, reg: Register::Polite, g, intent: true })
            } else {
                plan(Act::Refuse, None, Certainty::Sure, Register::Curt)
            }
        };
        out.borrow_mut().get_or_insert_with(Default::default).more = vec![(second, crate::basis::Basis::SelfModel)];
        return Some((first, None, 2 + slow));
    }
    if tells {
        let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
        Some((answers::Said::said(said), None, 2 + slow))
    } else if tr.organic && tr.intent {
        // Packet O4a: the refusal says why (a stranger: "I don't know you."), by what decides it.
        decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
        Some((answers::own::refusal(&answers::own::Ask { me, asker, now, reg: Register::Polite, g, intent: true }), None, 2 + slow))
    } else {
        decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
        Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow))
    }
}

/// "What can I do?" asks what there is to do, not what the speaker's work is.
fn of_what_can(m: &lingua::mcl::Message) -> bool {
    matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { attrs, .. }) if attrs.modality != lingua::mcl::Modality::None)
}
