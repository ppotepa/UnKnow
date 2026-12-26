//! What the one asked wants of life, what it would leave or become, whom it helps and guards, what was done to it and by
//! it: from its character, its trade and what it holds, always answered.
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, NodeId, Op, Role, Tense};
use lingua::concepts::Concept;
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use crate::answers::nonanswer::not_told;
use crate::answers::own::Ask;
use crate::answers::Said as _;

/// From this strength on a side of the character leads.
const LEADS: u8 = 60;

/// A statement of the one asked, written as its message.
fn say(a: &Ask, nodes: &str) -> Option<SpeechPlan> {
    let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}")).ok()?;
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, a.reg)
}

/// "What do you want from life?": what its character reaches for.
fn dream(a: &Ask, c: &world::Character) -> Option<SpeechPlan> {
    let rich = || say(a, "n0 Op Wants n1 n2 | n1 En speaker | n2 Ev Be theme:n1 quality:n3 t:fut | n3 En D Rich");
    let far = || say(a, "n0 Op Wants n1 n2 | n1 En speaker | n2 Ev See agent:n1 theme:n3 t:fut | n3 En D Capital given");
    let quiet = || say(a, "n0 Ev Want agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Home q:Quiet");
    match () {
        _ if c.ambition >= LEADS && c.ambition >= c.curiosity => rich(),
        _ if c.curiosity >= LEADS => far(),
        _ => quiet(),
    }.or_else(quiet)
}

/// "Yes, gladly.", "I don't want to build a house.": a thing never done draws the curious and the ambitious, and no
/// other. Not of what the one who asks has a part in, nor of a ware: that is an offer.
fn dreamt(a: &Ask, m: &Message, c: &world::Character, deed: NodeId) -> Option<SpeechPlan> {
    let Node::Ev { concept, roles, attrs } = m.nodes.get(usize::from(deed.0))? else { return None };
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    let whole = roles.iter().all(|(r, id)| match node(*id) {
        Some(Node::En(Ent::Addressee)) => *r == Role::Agent,
        Some(Node::En(Ent::Desc { concept, of: None, .. })) => crate::concepts::item_of_mcl(*concept).is_none(),
        Some(Node::En(Ent::Name(_) | Ent::Place(_) | Ent::Entry(_))) => true,
        _ => false,
    });
    if !whole || roles.len() < 2 || lingua::mcl::implied::is_state(*concept) || attrs.modality != lingua::mcl::Modality::None {
        return None;
    }
    if c.curiosity >= LEADS || c.ambition >= LEADS {
        return Some(Say::bare(lingua::acts::Act::Accept).register(a.reg).said());
    }
    let mut said = m.clone();
    said.act = MAct::Assert;
    said.certainty = lingua::mcl::Certainty::Sure;
    for n in &mut said.nodes {
        if *n == Node::En(Ent::Addressee) {
            *n = Node::En(Ent::Speaker);
        }
    }
    // the no is of the wish: every node moves up by one
    let up = |id: &mut NodeId| id.0 += 1;
    for n in &mut said.nodes {
        match n {
            Node::Ev { roles, .. } => roles.iter_mut().for_each(|(_, id)| up(id)),
            Node::Op { args, .. } => args.iter_mut().for_each(up),
            _ => {}
        }
    }
    said.nodes.insert(0, Node::Op { op: Op::Not, args: vec![NodeId(1)] });
    let said = said.canonical();
    said.validate().ok()?;
    let tongue = crate::speech::default_tongue();
    tongue.plan_of(&said, a.reg).filter(|p| tongue.preserves_plan(&said, p))
}

/// "I like it.", "I can't say that I like it.": of a doing one keeps up, by how content one is and how one holds to what is one's own.
fn liked_doing(a: &Ask, m: &Message, roles: &[(Role, NodeId)], c: &world::Character) -> Option<SpeechPlan> {
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Topic)?;
    let Node::Ev { roles: of, attrs, .. } = m.nodes.get(usize::from(id.0))? else { return None };
    let mine = of.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)));
    if !mine || attrs.negative {
        return None;
    }
    let me = crate::answers::me::Me::of(a.me, a.asker, a.now, a.g)?;
    let like = Say::new(lingua::acts::Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Third(2)).register(a.reg);
    Some(if me.calm() && !me.sad() && c.loyalty.max(c.patience) >= 40 { like } else { like.negated(true) }.said())
}

/// Whether the world's files have this trade make or sell the thing.
fn deals_in(trade: &str, thing: u32) -> bool {
    let files = worldgraph::graph();
    let (Some(mine), Some(thing)) = (crate::graph_view::trade_entry(trade), files.by_key(thing)) else { return false };
    files.rels.iter().any(|r| (r.r == "sells" || r.r == "makes") && r.a == mine && r.b == thing)
}

pub(super) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let person = a.g.sim.world().people.get(a.me.index())?;
    let c = &person.character;
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    // "Would you want to know if someone lied to you?": what is done to oneself one wants to know of
    if let (MAct::AskIf, Some(Node::Op { op: Op::If(_), args })) = (m.act, m.nodes.first()) {
        let [done, wish] = args.as_slice() else { return None };
        let of_me = |id: NodeId, role: Role| matches!(node(id), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, x)| *r == role && node(*x) == Some(&Node::En(Ent::Addressee))));
        let learns = matches!(node(*wish), Some(Node::Op { op: Op::Wants, args }) if matches!(args.as_slice(), [_, what] if of_me(*what, Role::Agent)
            && matches!(node(*what), Some(Node::Ev { concept, attrs, .. }) if legend::name_of(*concept) == "Know" && !attrs.negative)));
        let done_to_me = [Role::Recipient, Role::Patient, Role::Theme].into_iter().any(|r| of_me(*done, r));
        return (learns && done_to_me).then(|| Say::bare(lingua::acts::Act::Accept).register(a.reg).said());
    }
    // "Would you like to be rich?", "Do you want to leave this town?"
    if let (MAct::AskIf, Some(Node::Op { op: Op::Wants, args })) = (m.act, m.nodes.first()) {
        let [who, what] = args.as_slice() else { return None };
        let Some(Node::Ev { concept, roles, attrs }) = node(*what) else { return None };
        if node(*who) != Some(&Node::En(Ent::Addressee)) || attrs.negative {
            return None;
        }
        let quality = roles.iter().find(|(r, _)| *r == Role::Quality).and_then(|(_, id)| match node(*id) {
            Some(Node::En(Ent::Desc { concept, .. })) => Some(legend::name_of(*concept)),
            _ => None,
        });
        return match (legend::name_of(*concept), quality) {
            ("Be", Some("Rich")) if c.ambition >= 40 => say(a, "n0 Op Wants n1 n2 | n1 En speaker | n2 Ev Be theme:n1 quality:n3 t:fut | n3 En D Rich"),
            ("Be", Some("Rich")) => say(a, "n0 Ev Need agent:n1 theme:n2 t:now a:state neg | n1 En speaker | n2 En D Coin"),
            ("Leave", _) if c.curiosity >= LEADS && c.loyalty < LEADS => say(a, "n0 Op Wants n1 n2 | n1 En speaker | n2 Ev See agent:n1 theme:n3 t:fut | n3 En D Capital given"),
            ("Leave", _) => say(a, "n0 Ev Like agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Town given"),
            _ => dreamt(a, m, c, *what),
        };
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| match node(*id) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    });
    let kind = |r: Role| match at(r) {
        Some(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(legend::name_of(*concept)),
        _ => None,
    };
    let me = at(Role::Agent) == Some(&Ent::Addressee);
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    match (m.act, legend::name_of(*concept)) {
        // "Do you like keeping the house?"
        (MAct::AskIf, "Like") if me && !past => liked_doing(a, m, roles, c),
        // "What do you want from life?"
        (MAct::AskWh, "Want") if me && !past && at(Role::Theme) == Some(&Ent::Asked) && crate::answers::extra::core(m, roles) == 2 => dream(a, c),
        // "Do you often help people?"
        (MAct::AskIf, "Aid") if me && !past && kind(Role::Recipient) == Some("Person") => {
            let neg = if c.empathy >= 45 { "" } else { " neg" };
            say(a, &format!("n0 Ev Aid agent:n1 recipient:n2 t:now{neg} | n1 En speaker | n2 En D Person q:Plural"))
        }
        // "What happens to thieves here?"
        (MAct::AskWh, "Happen") if !past && at(Role::Topic) == Some(&Ent::Asked) && kind(Role::Patient) == Some("Bad") =>
            say(a, "n0 Ev Protect agent:n1 theme:n2 t:now | n1 En D Warden given | n2 En D Town given"),
        // "I want to report a crime."
        (MAct::Request, "Tell") if at(Role::Agent) == Some(&Ent::Speaker) && at(Role::Recipient) == Some(&Ent::Addressee) => {
            let m = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Happen topic:n1 t:past | n1 En asked").ok()?;
            crate::speech::default_tongue().plan_of(&m, a.reg)
        }
        // "Can I buy a pot?": a thing the town has a word for and nobody trades in
        (MAct::Request | MAct::AskIf, "Buy") if at(Role::Agent) == Some(&Ent::Speaker)
            && matches!(at(Role::Theme), Some(Ent::Entry(k)) if !deals_in(&person.trade, *k)) => {
            let mut no = m.clone();
            no.act = MAct::Assert;
            no.certainty = lingua::mcl::Certainty::Sure;
            no.nodes[0] = Node::Ev { concept: legend::concept("Sell")?, roles: roles.clone(), attrs: lingua::mcl::Attrs { tense: Some((Tense::Now, None)), negative: true, ..lingua::mcl::Attrs::NONE } };
            let no = no.canonical();
            no.validate().ok()?;
            crate::speech::default_tongue().plan_of(&no, a.reg)
        }
        // "How much do you earn?"
        (MAct::AskWh, "Earn") if me && at(Role::Amount) == Some(&Ent::Asked) => Some(not_told(a.me, a.asker, a.g)),
        // "What should I see here?"
        (MAct::AskWh, "See" | "Visit") if at(Role::Agent) == Some(&Ent::Speaker) && attrs.modality == lingua::mcl::Modality::Should && at(Role::Theme) == Some(&Ent::Asked) => {
            let world = a.g.sim.world();
            let place = [world::PlaceKind::Square, world::PlaceKind::Tavern].into_iter().find_map(|k| world.places.iter().find(|p| p.kind == k && p.id != person.work))?;
            let mut said = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:now m:should | n1 En addressee | n2 En name:0 | names X").ok()?;
            *said.names.first_mut()? = place.name.clone();
            crate::speech::default_tongue().plan_of(&said, a.reg)
        }
        _ => None,
    }
}
