//! What is heard is kept (docs/lingua.md 13.7, step 3S8b): the normaliser from the listener's
//! reading of a line to the `Held` that its memory takes. Pure: no caller yet (3S8c calls it),
//! and the reader's message is never stored, only the narrow claim that `Claim::try_from_message`
//! accepts.
use kernel::{GameTime, PersonId, Unit};
use know::claim::Claim;
use know::Held;
use lingua::english::speech::heard as reading_to_mcl;
use lingua::english::{Act, Arg, Certainty, Content, Reading, Time};
use know::Minds;
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{self, Attrs, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense};
use world::Evidence;

/// Every reason a line is refused. A refusal changes nothing: the line is understood, and
/// answered or not as before. The last nine are `try_from_message`'s own reasons (lingua's
/// `to_frame`), passed on as they come.
pub const REASONS: [&str; 23] = [
    "dont_know", "act", "stock", "lost", "via", "wish", "condition", "asked", "name", "place", "future", "time",
    "modality", "header", "source", "shape", "concept", "attribute", "role", "participant", "thing", "certainty", "depth",
];

/// The most an opinion told on can be believed, in percent.
pub const OPINION_CAP: u8 = 40;

/// What the listener knows at the moment of the line.
pub struct Hearing<'a> {
    /// The one who hears.
    pub listener: PersonId,
    /// The one who spoke to the listener (the player's person id for the player).
    pub speaker: PersonId,
    /// The listener's trust in the speaker, from -100 to 100 (`Relation::trust`).
    pub trust: i8,
    /// The moment of the line.
    pub now: GameTime,
    /// A name the listener knows, turned into the person it stands for; None when the listener
    /// has not met anyone of that name.
    pub known: &'a dyn Fn(&str) -> Option<PersonId>,
    /// How likely the claim is to the listener, in percent (`plausible.rs`); `None` is the old reckoning, by trust alone.
    pub likely: Option<&'a dyn Fn(&Claim) -> u8>,
}

/// A line that is kept: the claim, and the person it was reported through, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heard {
    pub held: Held,
    pub via_said: Option<PersonId>,
}

/// A line that is not kept, with the reason from `REASONS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub reason: &'static str,
}

fn refuse(reason: &'static str) -> Refused {
    Refused { reason }
}

fn pct(p: i32) -> i32 {
    i32::from(Unit::from_percent(p as u8).0)
}

/// Normalises a heard reading with optional Stage 9 wide MCL admission and listening-scaled confidence (`0..=100`).
pub fn normalise_with(r: &Reading, h: &Hearing, wide: bool, listening: u8) -> Result<Heard, Refused> {
    let (message, lost) = reading_to_mcl(r);
    normalise_message(r, h, wide, listening, &message, !lost.0.is_empty(), None)
}

/// Bind the proposition of a truth question for a read-only claim lookup.
pub(crate) fn proposition(r: &Reading, h: &Hearing, wide: bool) -> Option<Claim> {
    let (mut message, lost) = reading_to_mcl(r);
    if message.act != mcl::Act::AskIf {
        return None;
    }
    message.act = mcl::Act::Assert;
    message.certainty = mcl::Certainty::Sure;
    let mut reading = r.clone();
    reading.certainty = Certainty::Sure;
    normalise_message(&reading, h, wide, 100, &message, !lost.0.is_empty(), None).ok().map(|heard| heard.held.claim)
}

/// A heard schedule may contain two independent assertions about one site.
pub(crate) fn normalise_line(r: &Reading, h: &Hearing, wide: bool, listening: u8) -> Result<Vec<Heard>, Refused> {
    let (message, lost) = reading_to_mcl(r);
    let has_loss = !lost.0.is_empty();
    if let Some(roots) = wide.then(|| schedule_roots(&message)).flatten() {
        return roots.into_iter().map(|root| normalise_message(r, h, wide, listening, &message, has_loss, Some(root))).collect();
    }
    normalise_message(r, h, wide, listening, &message, has_loss, None).map(|heard| vec![heard])
}

fn normalise_message(r: &Reading, h: &Hearing, wide: bool, listening: u8, m: &Message,
    has_loss: bool, component: Option<usize>) -> Result<Heard, Refused> {
    if r.certainty == Certainty::DontKnow {
        return Err(refuse("dont_know"));
    }
    let reported = m.act == mcl::Act::Report;
    let act_ok = if wide {
        matches!(m.act, mcl::Act::Assert | mcl::Act::Report | mcl::Act::Promise | mcl::Act::Offer)
    } else {
        reported || m.act == mcl::Act::Assert
    };
    if !act_ok {
        return Err(refuse("act"));
    }
    // Who said it, and the event it is about: a report is the proposition inside its `Says`.
    let (root, via, hops, evidence, base) = match m.nodes.first() {
        Some(Node::Op { op: Op::Says, args }) if reported && args.len() == 2 => {
            let Some(via) = holder(m, args[0], h) else { return Err(refuse("via")) };
            // What a person thinks a third thinks or says is a third level of telling: not carried (the reader refuses the nested
            // opinion; a nested report is refused here, with its reason).
            if matches!(m.nodes.get(usize::from(args[1].0)), Some(Node::Op { op: Op::Says | Op::Believes | Op::Knows, .. })) {
                return Err(refuse("depth"));
            }
            // An opinion ("Alta thinks Tom stole the bread."): held as an opinion of the holder, told by the speaker, never as a fact.
            let kind = if r.certainty == Certainty::Guess { Evidence::Opinion } else { Evidence::Hearsay };
            (usize::from(args[1].0), Some(via), 2u8, kind, 45)
        }
        Some(_) if !reported => (0, None, 1u8, Evidence::Told, 70),
        _ => return Err(refuse("act")),
    };
    let root = component.unwrap_or(root);
    if !wide && is_stock(m, root) {
        return Err(refuse("stock"));
    }
    if has_loss {
        return Err(refuse("lost"));
    }
    let mut nodes = m.nodes.clone();
    if root != 0 {
        nodes[0] = nodes.get(root).cloned().ok_or(refuse("shape"))?;
    }
    let live = reachable(&nodes);
    // "I" in a report is the one reported, "you" is the listener; names become the people the
    // listener knows.
    let me = via.unwrap_or(h.speaker);
    for i in 0..nodes.len() {
        if !live[i] {
            continue;
        }
        let rewritten = match &nodes[i] {
            Node::En(Ent::Name(k)) => {
                let name = m.names.get(usize::from(*k)).ok_or(refuse("name"))?;
                let who = (h.known)(name).ok_or(refuse("name"))?;
                Node::En(Ent::Person(who.0))
            }
            Node::En(Ent::Speaker) => Node::En(Ent::Person(me.0)),
            Node::En(Ent::Addressee) => Node::En(Ent::Person(h.listener.0)),
            Node::En(Ent::Asked) => return Err(refuse("asked")),
            Node::Op { op, .. } => return Err(refuse(if i == 0 && *op == Op::Wants { "wish" } else { "condition" })),
            _ => continue,
        };
        nodes[i] = rewritten;
    }
    if live.iter().enumerate().any(|(i, &l)| l && i != 0 && matches!(nodes[i], Node::Ev { .. })) {
        return Err(refuse("shape"));
    }
    let Some(Node::Ev { concept, roles, attrs }) = nodes.first().cloned() else { return Err(refuse("shape")) };
    let ev_name = legend::name_of(concept);
    let mod_ok = attrs.modality == Modality::None
        || (wide
            && ((m.act == mcl::Act::Promise && attrs.modality == Modality::Intend)
                || (m.act == mcl::Act::Offer && attrs.modality == Modality::Can)));
    if !mod_ok {
        return Err(refuse("modality"));
    }
    for (role, id) in &roles {
        let node = nodes.get(usize::from(id.0)).ok_or(refuse("shape"))?;
        match role {
            Role::Agent | Role::Patient | Role::Recipient | Role::Source | Role::Goal => {
                if let Node::En(Ent::Desc { concept: dc, .. }) = node {
                    let allow_wide_person =
                        wide && *role == Role::Patient && matches!(ev_name, "Be" | "Know" | "Like");
                    if !allow_wide_person
                        && legend::get(*dc).is_some_and(|e| matches!(e.class, Class::Person | Class::Trade))
                    {
                        return Err(refuse("name"));
                    }
                }
            }
            Role::Place if !matches!(node, Node::En(Ent::Place(_))) => {
                let allow_wide_place = wide
                    && matches!(
                        node,
                        Node::En(Ent::Desc { concept: dc, .. })
                            if legend::get(*dc).is_some_and(|e| e.class == Class::Place)
                    );
                if !allow_wide_place {
                    return Err(refuse("place"));
                }
            }
            _ => {}
        }
    }
    let time = roles.iter().find(|(r, _)| *r == Role::Time).and_then(|(_, id)| nodes.get(usize::from(id.0)));
    let allow_future = wide && m.act == mcl::Act::Promise;
    let keeps_schedule_time = wide && keeps_schedule_time(ev_name, &roles, &nodes, time);
    let day = when_with(attrs.tense, time.filter(|_| !keeps_schedule_time), h.now, allow_future).map_err(refuse)?;
    let mut roles: Vec<(Role, NodeId)> = roles.into_iter()
        .filter(|(role, _)| keeps_schedule_time || *role != Role::Time).collect();
    // Coins said of a deed are the thing it is about ("gave Ilse 5 coins"): they take the theme,
    // which the reader filled with an unknown thing when nothing was said.
    if let Some(a) = roles.iter().position(|(r, id)| *r == Role::Amount && matches!(nodes.get(usize::from(id.0)), Some(Node::Nu { coins: true, .. }))) {
        let coins = roles[a].1;
        match roles.iter().position(|(r, _)| *r == Role::Theme) {
            Some(t) if matches!(nodes.get(usize::from(roles[t].1 .0)), Some(Node::En(Ent::Unknown))) => {
                roles[t].1 = coins;
                roles.remove(a);
            }
            None => roles[a].0 = Role::Theme,
            Some(_) => {}
        }
    }
    if let Some(n) = day.filter(|_| !keeps_schedule_time) {
        let id = NodeId(u8::try_from(nodes.len()).map_err(|_| refuse("shape"))?);
        nodes.push(Node::Nu { n, coins: false });
        roles.push((Role::Time, id));
    }
    let out_act = if wide && matches!(m.act, mcl::Act::Promise | mcl::Act::Offer) {
        m.act
    } else {
        mcl::Act::Assert
    };
    let out_tense = if out_act == mcl::Act::Promise && day.is_none() && matches!(attrs.tense, Some((Tense::Future, _))) {
        Some((Tense::Future, None))
    } else {
        None
    };
    let out_modality = if out_act == mcl::Act::Offer && attrs.modality == Modality::Can {
        Modality::Can
    } else if out_act == mcl::Act::Promise && attrs.modality == Modality::Intend {
        Modality::Intend
    } else {
        Modality::None
    };
    nodes[0] = Node::Ev {
        concept,
        roles,
        attrs: Attrs { tense: out_tense, aspect: attrs.aspect, negative: attrs.negative, modality: out_modality },
    };
    // The narrow message: an Assert (or Promise/Offer in wide mode), sure, from no source, between the speaker and the addressee.
    let narrow = Message {
        act: out_act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: Source::None,
        nodes,
        names: Vec::new(),
    }
    .canonical();
    let claim = if wide {
        Claim::try_from_message_wide(&narrow)
    } else {
        Claim::try_from_message(&narrow)
    }
    .map_err(|e| refuse(e.first().copied().unwrap_or("shape")))?;
    // The town's rule for a telling (know's `version`): 70 percent first-hand, 45 hearsay, scaled
    // by trust, minus 8 for each hop after the first; then the reader's own doubt.
    let trust = i32::from(h.trust);
    let factor = if trust >= 0 { 100 + 30 * trust / 100 } else { 100 + 50 * trust / 100 };
    let mut c = pct(base) * factor / 100 - pct(8) * (i32::from(hops) - 1);
    // Hearsay is discounted once: the reader already gives reported speech "Heard", and that is its
    // discount, so a report takes no second two fifths off (coordinator's correction to lingua.md 13.7).
    c = match r.certainty {
        Certainty::Think => c * 4 / 5,
        Certainty::Heard if reported => c,
        Certainty::Heard | Certainty::Guess => c * 3 / 5,
        Certainty::Sure | Certainty::DontKnow => c,
    };
    let listening = listening.min(100);
    if listening < 100 {
        c = c * (40 + i32::from(listening) * 60 / 100) / 100;
    }
    // How believable the content is (docs/lingua.md section 22.16): a telling no rule speaks of keeps the old reckoning, a
    // likelier one gains, a less likely one loses.
    if let Some(likely) = h.likely {
        c = c * i32::from(likely(&claim).min(100)) / i32::from(crate::plausible::NEUTRAL);
    }
    // An opinion is worth little whoever carries it: never above 40 percent, whatever the trust and the likelihood.
    if evidence == Evidence::Opinion {
        c = c.min(pct(i32::from(OPINION_CAP)));
    }
    let conf = c.clamp(pct(5), pct(95));
    let held = Held {
        claim,
        confidence: Unit(conf as u16),
        evidence,
        teller: Some(h.speaker),
        via,
        hops,
        acquired: h.now,
        worn: 0,
    };
    Ok(Heard { held, via_said: via })
}

fn schedule_roots(message: &Message) -> Option<Vec<usize>> {
    let node = |id: NodeId| message.nodes.get(usize::from(id.0));
    let body = match (message.act, message.nodes.first()?) {
        (mcl::Act::Assert, body) => body,
        (mcl::Act::Report, Node::Op { op: Op::Says, args }) => node(*args.get(1)?)?,
        _ => return None,
    };
    let Node::Op { op: Op::And, args } = body else { return None };
    let [a, b] = args.as_slice() else { return None };
    let event = |id: NodeId| {
        let Node::Ev { concept, attrs, roles } = node(id)? else { return None };
        let role = |r| roles.iter().find(|(k, _)| *k == r).and_then(|(_, n)| node(*n));
        let Node::En(Ent::Place(place)) = role(Role::Theme)? else { return None };
        let verb = legend::name_of(*concept);
        if keeps_schedule_time(verb, roles, &message.nodes, role(Role::Time)) {
            Some((verb, *place, usize::from(id.0)))
        } else if verb == "Open" && attrs.negative && attrs.modality == Modality::Can
            && attrs.tense == Some((Tense::Now, None)) && role(Role::Agent) == Some(&Node::En(Ent::Speaker)) {
            Some((verb, *place, usize::from(id.0)))
        } else {
            None
        }
    };
    let (a, ap, ai) = event(*a)?;
    let (b, bp, bi) = event(*b)?;
    if ap != bp { return None; }
    match (a, b) {
        ("Be", "BusinessClose") | ("BusinessClose", "Be") => Some(vec![ai, bi]),
        ("Open", "BusinessOpen") => Some(vec![bi]),
        ("BusinessOpen", "Open") => Some(vec![ai]),
        _ => None,
    }
}

fn keeps_schedule_time(verb: &str, roles: &[(Role, NodeId)], nodes: &[Node], time: Option<&Node>) -> bool {
    let node = |role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| nodes.get(usize::from(id.0)));
    if !matches!(node(Role::Theme), Some(Node::En(Ent::Place(_)))) { return false; }
    match (verb, time) {
        ("BusinessOpen" | "BusinessClose", Some(Node::En(Ent::Desc { concept, count: Some(0..=24), .. }))) =>
            legend::name_of(*concept) == "ClockHour",
        ("Be", Some(Node::En(Ent::Desc { concept, count: None, .. }))) =>
            legend::name_of(*concept) == "Night" && matches!(node(Role::Quality),
                Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Shut"),
        _ => false,
    }
}

/// The claim a reading makes for the listener, or the reason it makes none.
pub fn normalise(r: &Reading, h: &Hearing) -> Result<Heard, Refused> {
    normalise_with(r, h, false, 100)
}

/// The names the listener knows, as `normalise` takes them: a resident the listener has met (a familiarity
/// above zero) whose name, or first name, it is; one person only, else none (a name is not guessed).
pub fn met<'a>(people: &'a [world::Person], minds: &'a Minds, listener: PersonId) -> impl Fn(&str) -> Option<PersonId> + 'a {
    move |name: &str| {
        let mut found = people.iter().enumerate().filter(|(i, p)| {
            let first = p.name.split_whitespace().next().unwrap_or("");
            (p.name == name || first == name) && minds.relation(listener, PersonId(*i as u32)).familiarity > 0
        });
        let (i, _) = found.next()?;
        found.next().is_none().then_some(PersonId(i as u32))
    }
}

/// What the listener answers to a yes-or-no question about what they were told (lingua.md 13.7, section 4):
/// the question read as a claim, the way a telling is normalised (its act taken as an assertion). If a belief
/// of the listener covers that claim, the content of the question is to be said as an Assert, with the
/// sureness the belief's confidence gives: Sure from 80 percent, Think from 50, else Guess. None when the
/// question is no claim or nothing held covers it: the answer is then "I don't know", as before.
pub fn recall_plan(r: &Reading, h: &Hearing, minds: &Minds) -> Option<(Content, Certainty)> {
    let mut asked = r.clone();
    asked.utt.act = Act::Assert;
    // The question is asked by its roles: the tense its words carry (a past with no day) is no day to look for.
    if let Some(c) = asked.utt.content.as_mut() {
        if lingua::english::speech::frame_only() {
            // the frame reader's message of the question, asserted and with the tense of its event left out
            if let Some(m) = c.frame.as_mut().and_then(|f| f.message.as_mut()) {
                m.act = mcl::Act::Assert;
                m.certainty = mcl::Certainty::Sure;
                if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
                    attrs.tense = None;
                }
            }
        } else {
            c.frame = None;
        }
    }
    asked.certainty = Certainty::Sure;
    let claim = normalise(&asked, h).ok()?.held.claim;
    let held = minds.held(h.listener, &claim)?;
    let certainty = if held.confidence.0 >= Unit::from_percent(80).0 {
        Certainty::Sure
    } else if held.confidence.0 >= Unit::from_percent(50).0 {
        Certainty::Think
    } else {
        Certainty::Guess
    };
    // The answer is said from the listener's side: the asker is "you" and the listener "I" or "me", so the
    // speaker and the addressee of the question swap; anyone else keeps the name the question gave them.
    let mut c = r.utt.content.clone()?;
    for a in [&mut c.agent, &mut c.patient, &mut c.owner, &mut c.place, &mut c.thing, &mut c.source] {
        *a = match std::mem::replace(a, Arg::None) {
            Arg::Speaker => Arg::Addressee,
            Arg::Addressee => Arg::Speaker,
            other => other,
        };
    }
    // The day is the held claim's, from now: yesterday is the past ("gave"); the realiser has no other past.
    c.time = match held.claim.gist().time {
        world::Moment::Day(d) if d.saturating_add(1) == h.now.day() as u32 => Time::Yesterday,
        world::Moment::Day(d) if d == h.now.day() as u32 => Time::Today,
        world::Moment::Day(d) => Time::Day(d),
        _ => Time::None,
    };
    Some((c, certainty))
}

/// The person a report is made through: a person, or a name the listener knows, or the speaker.
fn holder(m: &Message, id: NodeId, h: &Hearing) -> Option<PersonId> {
    match m.nodes.get(usize::from(id.0))? {
        Node::En(Ent::Person(p)) => Some(PersonId(*p)),
        Node::En(Ent::Name(k)) => (h.known)(m.names.get(usize::from(*k))?),
        Node::En(Ent::Speaker) => Some(h.speaker),
        _ => None,
    }
}

/// A statement of stock: `Have` or `Cost` with a number (a count on the thing, or coins). It is
/// kept by the state path, not as a claim.
fn is_stock(m: &Message, root: usize) -> bool {
    let event = matches!(m.nodes.get(root), Some(Node::Ev { concept, .. }) if matches!(legend::name_of(*concept), "Have" | "Cost"));
    event && m.nodes.iter().any(|n| matches!(n, Node::Nu { .. } | Node::En(Ent::Desc { count: Some(_), .. })))
}

/// The nodes a walk from the root reaches.
fn reachable(nodes: &[Node]) -> Vec<bool> {
    let mut live = vec![false; nodes.len()];
    let mut todo = vec![0usize];
    while let Some(i) = todo.pop() {
        let Some(n) = nodes.get(i) else { continue };
        if live[i] {
            continue;
        }
        live[i] = true;
        match n {
            Node::Ev { roles, .. } => todo.extend(roles.iter().map(|(_, id)| usize::from(id.0))),
            Node::Op { args, .. } => todo.extend(args.iter().map(|id| usize::from(id.0))),
            Node::En(Ent::Desc { of: Some(id), .. }) => todo.push(usize::from(id.0)),
            _ => {}
        }
    }
    live
}

/// The day of the claim, absolute: `None` is the unknown day. A past tense with no day is the
/// unknown day, never today; a future is refused unless `allow_future` is set (wide promises).
fn when_with(
    tense: Option<(Tense, Option<i16>)>,
    time: Option<&Node>,
    now: GameTime,
    allow_future: bool,
) -> Result<Option<u32>, &'static str> {
    if !allow_future && matches!(tense, Some((Tense::Future, _))) {
        return Err("future");
    }
    let today = u32::try_from(now.day()).unwrap_or(u32::MAX);
    match time {
        Some(Node::Nu { n, coins: false }) => Ok(Some(*n)),
        Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, .. })) if qualities.is_empty() => {
            match legend::name_of(*concept) {
                "Today" => Ok(Some(today)),
                "Yesterday" => today.checked_sub(1).map(Some).ok_or("time"),
                "Tomorrow" if allow_future => today.checked_add(1).map(Some).ok_or("time"),
                "Tomorrow" => Err("future"),
                _ => Err("time"),
            }
        }
        Some(_) => Err("time"),
        None => Ok(match tense {
            Some((Tense::Now, _)) => Some(today),
            _ => None,
        }),
    }
}

/// What a claim just heard does to what the listener already holds from the same teller or another (packet P29a).
/// Pure: it only reads, and the caller decides what to store. A correction by the same teller is stored with `take_in_heard`, which uses `Minds::withdraw_held` (P29b)
/// so the teller is not branded a liar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Correction<'a> {
    /// Nothing held contradicts it.
    None,
    /// The same teller gave a contradicting claim of the same kind before: the older one is what the teller says
    /// no more ("It was Mara, not Tom."). It is kept as said once and withdrawn, never dropped.
    Replaces(&'a Held),
    /// Another teller holds a contradicting claim: a disagreement, both stay with their tellers.
    Disagrees(&'a Held),
}

/// Which of the listener's held claims the newly heard one corrects or contradicts. The same teller's newest
/// contradicting claim comes first (ties by the order of the claims, so the answer does not depend on storage order);
/// then the contradicting claim of the lowest teller id.
pub(crate) fn correction<'a>(heard: &Heard, held: &'a [Held]) -> Correction<'a> {
    let new = &heard.held;
    let clashes = held.iter().filter(|h| h.claim.same_kind_as(&new.claim) && h.claim.contradicts(&new.claim));
    let same = clashes.clone().filter(|h| h.teller.is_some() && h.teller == new.teller)
        .max_by(|a, b| (a.acquired, &a.claim).cmp(&(b.acquired, &b.claim)));
    if let Some(old) = same {
        return Correction::Replaces(old);
    }
    match clashes.min_by(|a, b| (a.teller, &a.claim).cmp(&(b.teller, &b.claim))) {
        Some(other) => Correction::Disagrees(other),
        None => Correction::None,
    }
}

/// Stores a heard line in the listener's mind. A teller who gives a contradicting claim of the same kind as one
/// it gave before is correcting itself: that goes through `Minds::withdraw_held` (the rule `is_correction` in `know`
/// decides, so a correction is no lie and a second change is), not through the ordinary hearing.
pub(crate) fn take_in_heard(minds: &mut Minds, who: PersonId, heard: Heard, now: GameTime) {
    let old = match correction(&heard, minds.held_of(who)) {
        Correction::Replaces(old) => Some(old.claim.clone()),
        _ => None,
    };
    match (old, heard.held.teller) {
        (Some(old), Some(teller)) => { minds.withdraw_held(who, teller, &old, Some(heard.held), now); }
        _ => { minds.hear_held(who, heard.held, now); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Stand;
    use crate::speech::{Spoken, Utter, Volume};
    use crate::{Board, Ctx, Life};
    use kernel::PlaceId;
    use lingua::english::{Concept, Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;

    const LISTENER: PersonId = PersonId(1);
    const SPEAKER: PersonId = PersonId(4);
    const BRAN: PersonId = PersonId(2);
    const ILSE: PersonId = PersonId(3);

    fn known(name: &str) -> Option<PersonId> {
        match name {
            "Bran" => Some(BRAN),
            "Ilse" => Some(ILSE),
            _ => None,
        }
    }

    /// The first reading of a line, as the listener's analysis gives it.
    fn read(text: &str) -> Reading {
        Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next().expect("a reading")
    }

    fn hearing<'a>(known: &'a dyn Fn(&str) -> Option<PersonId>) -> Hearing<'a> {
        Hearing { listener: LISTENER, speaker: SPEAKER, trust: 0, now: GameTime(10 * GameTime::DAY), known, likely: None }
    }

    fn refusal(text: &str) -> &'static str {
        normalise(&read(text), &hearing(&known)).expect_err("refused").reason
    }

    #[test]
    fn public_schedule_time_survives_wide_hearing() {
        use lingua::english::{dialogue::Hours, lead::Response, Register};
        for (when, time, bound) in [(Hours::Opening, "ClockHour", 8), (Hours::Night, "Night", 23)] {
            let plan = Response::Schedule { site: "The Ember Plow".into(), id: 42, opens: 8, closes: 23,
                when, daypart: (when == Hours::Night).then_some(Concept::Night), open: true, request: false }
                .plan(Register::Plain);
            let reading = Reading { utt: plan.utt, confidence: 92, certainty: plan.certainty };
            let heard = normalise_with(&reading, &hearing(&known), true, 100).expect("public schedule claim");
            let claim = &heard.held.claim;
            assert_eq!(claim.gist().place, world::Site::At(PlaceId(42)));
            assert_eq!(claim.gist().time, world::Moment::ClockHour(bound));
            let message = claim.message();
            let Node::Ev { roles, .. } = &message.nodes[0] else { panic!("expected a schedule event"); };
            let id = roles.iter().find(|(role, _)| *role == Role::Time).unwrap().1;
            assert!(matches!(&message.nodes[id.0 as usize], Node::En(Ent::Desc { concept, .. })
                if legend::name_of(*concept) == time));
            assert_eq!(heard.held.evidence, Evidence::Told);
            assert_eq!(heard.held.teller, Some(SPEAKER));
        }
    }

    #[test]
    fn a_compound_schedule_keeps_only_the_asserted_components() {
        use lingua::english::{dialogue::Hours, lead::Response, Register};
        for (when, request, transition, hour, count) in [
            (Hours::Now, true, "BusinessOpen", 8, 1),
            (Hours::Night, false, "BusinessClose", 23, 2),
        ] {
            let plan = Response::Schedule { site: "The Ember Plow".into(), id: 42, opens: 8, closes: 23,
                when, daypart: (when == Hours::Night).then_some(Concept::Night), open: false, request }
                .plan(Register::Plain);
            let reading = Reading { utt: plan.utt, confidence: 92, certainty: plan.certainty };
            let original = reading_to_mcl(&reading).0;
            let report = lingua::english::lead::report_plan(&original).expect("reportable schedule");
            let reported = Reading { utt: report.utt, confidence: 92, certainty: report.certainty };
            let claims = normalise_line(&reading, &hearing(&known), true, 100).expect("public schedule claims");
            let reported_claims = normalise_line(&reported, &hearing(&known), true, 100).expect("reported schedule claims");
            assert_eq!(claims.len(), count);
            assert_eq!(reported_claims.len(), count);
            for heard in reported_claims {
                assert_eq!(heard.held.evidence, Evidence::Hearsay);
                assert_eq!(heard.held.via, Some(SPEAKER));
                assert!(claims.iter().any(|direct| direct.held.claim == heard.held.claim));
            }
            assert!(claims.iter().any(|heard| heard.held.claim.gist().verb == transition
                && heard.held.claim.gist().time == world::Moment::ClockHour(hour)));
            for heard in claims {
                let gist = heard.held.claim.gist();
                assert_ne!(gist.verb, "Open");
                assert_eq!(gist.place, world::Site::At(PlaceId(42)));
                assert_eq!(heard.held.evidence, Evidence::Told);
                assert_eq!(heard.held.teller, Some(SPEAKER));
            }
        }
    }


    #[test]
    fn each_field_of_the_table() {
        let k = known;
        let h = hearing(&k);
        // A first-hand telling, yesterday: the claim, the day, Told, one hop, 70 percent.
        let heard = normalise(&read("Bran gave Ilse the bread yesterday."), &h).expect("kept");
        let held = &heard.held;
        let view = held.claim.gist();
        assert_eq!(view.verb, "Give");
        assert_eq!(view.agent, world::Who::Person(BRAN));
        assert_eq!(view.patient, world::Who::Person(ILSE));
        assert_eq!(view.thing, world::Stuff::Item(0));
        assert_eq!(view.time, world::Moment::Day(9));
        assert_eq!(view.mode, world::Stance::Fact);
        assert_eq!(held.evidence, Evidence::Told);
        assert_eq!(held.teller, Some(SPEAKER));
        assert_eq!(held.via, None);
        assert_eq!(held.hops, 1);
        assert_eq!(held.confidence, Unit(pct(70) as u16));
        assert_eq!(held.acquired, h.now);
        assert_eq!(held.worn, 0);
        assert_eq!(heard.via_said, None);
        // Coins said of a deed are its thing.
        assert_eq!(normalise(&read("Bran gave Ilse 5 coins."), &h).expect("kept").held.claim.gist().thing, world::Stuff::Coins(5));
        // A negative line is a negative claim.
        assert_eq!(normalise(&read("Bran does not give Ilse the bread."), &h).expect("kept").held.claim.gist().mode, world::Stance::Not);
        // Reported speech, sure as the reader says it: hearsay, through the one who said it, two hops,
        // 45 percent less 8 for the second hop.
        let mut sure = read("Ilse said Bran gave Ilse the bread.");
        sure.certainty = Certainty::Sure;
        let heard = normalise(&sure, &h).expect("kept");
        assert_eq!(heard.held.evidence, Evidence::Hearsay);
        assert_eq!(heard.held.via, Some(ILSE));
        assert_eq!(heard.via_said, Some(ILSE));
        assert_eq!(heard.held.hops, 2);
        assert_eq!(heard.held.confidence, Unit((pct(45) - pct(8)) as u16));
        // The reader's own "Heard" on a report is its one discount: the same as "Sure" (see below).
        let heard = normalise(&read("Ilse said Bran gave Ilse the bread."), &h).expect("kept");
        assert_eq!(heard.held.confidence, Unit((pct(45) - pct(8)) as u16));
        // Trust at full adds 30 percent of the base.
        let full = Hearing { trust: 100, ..hearing(&k) };
        assert_eq!(normalise(&read("Bran gave Ilse the bread."), &full).expect("kept").held.confidence, Unit((pct(70) * 130 / 100) as u16));
        // The reader's Think takes a fifth off, Guess two fifths.
        let mut thought = read("Bran gave Ilse the bread.");
        thought.certainty = Certainty::Think;
        assert_eq!(normalise(&thought, &h).expect("kept").held.confidence, Unit((pct(70) * 4 / 5) as u16));
        let mut guessed = read("Bran gave Ilse the bread.");
        guessed.certainty = Certainty::Guess;
        assert_eq!(normalise(&guessed, &h).expect("kept").held.confidence, Unit((pct(70) * 3 / 5) as u16));
        // A deed the speaker did, said of self: the speaker is the giver, Told.
        let own = normalise(&read("I gave Ilse the bread."), &h).expect("kept");
        assert_eq!(own.held.claim.gist().agent, world::Who::Person(SPEAKER));
        assert_eq!(own.held.evidence, Evidence::Told);
        // Today is the day of the line; no day said is the unknown day.
        assert_eq!(normalise(&read("Bran gave Ilse the bread today."), &h).expect("kept").held.claim.gist().time, world::Moment::Day(10));
        assert_eq!(normalise(&read("Bran gave Ilse the bread."), &h).expect("kept").held.claim.gist().time, world::Moment::Unknown);
    }

    #[test]
    fn each_refusal_has_a_case() {
        let k = known;
        let h = hearing(&k);
        assert_eq!(refusal("Did Bran give Ilse the bread?"), "act");
        assert_eq!(refusal("Hello."), "act");
        let mut doubtful = read("Bran gave Ilse the bread.");
        doubtful.certainty = Certainty::DontKnow;
        assert_eq!(normalise(&doubtful, &h).expect_err("refused").reason, "dont_know");
        assert_eq!(refusal("Bran has 3 loaves."), "stock");
        assert_eq!(refusal("The bread costs 2 coins."), "stock");
        // with no one spoken of "he" is no message of the frame reader (packet 6L9): refused as "shape" there, as "lost" by the older reader
        assert!(matches!(refusal("He gave Ilse the bread."), "lost" | "shape"));
        assert_eq!(refusal("Zed said Bran gave Ilse the bread."), "via");
        assert_eq!(refusal("Bran wants to give Ilse the bread."), "wish");
        assert_eq!(refusal("Bran needs to give Ilse the bread."), "modality");
        assert_eq!(refusal("Bran gives Ilse the bread tomorrow."), "future");
        assert_eq!(refusal("Bran gave Mira the bread."), "name");
        assert_eq!(refusal("Bran gave the baker the bread."), "name");
        assert_eq!(refusal("Bran gave Ilse the bread in the town."), "place");
        assert_eq!(refusal("Bran ate the bread."), "concept");
        assert_eq!(refusal("Bran gave Ilse the bread for 2 coins."), "role");
        assert_eq!(refusal("The bread gave Ilse the bread."), "participant");
        assert_eq!(refusal("Bran gave Ilse the stone."), "thing");
        assert_eq!(refusal("Bran gave Ilse the bread because Ilse gave Bran the bread."), "condition");
        let early = Hearing { now: GameTime(0), ..hearing(&k) };
        assert_eq!(normalise(&read("Bran gave Ilse the bread yesterday."), &early).expect_err("refused").reason, "time");
        // The reasons no reading of these lines reaches: this module writes the header, the source,
        // the sureness and the aspect itself; `reading_to_mcl` turns an unfilled question word into an
        // unknown; a root that is not an event does not come from these lines; and the reader itself refuses a nested
        // report, so the depth refusal here is only a guard.
        const NOT_REACHED: [&str; 7] = ["header", "source", "certainty", "attribute", "asked", "shape", "depth"];
        let covered = [
            "dont_know", "act", "stock", "lost", "via", "wish", "modality", "future", "name", "place", "concept",
            "role", "participant", "thing", "condition", "time",
        ];
        for reason in REASONS {
            assert!(covered.contains(&reason) || NOT_REACHED.contains(&reason), "no case for {reason}");
        }
    }

    #[test]
    fn a_relative_day_is_absolute() {
        let k = known;
        let h = hearing(&k);
        let day = |text: &str| normalise(&read(text), &h).expect("kept").held.claim.gist().time;
        assert_eq!(day("Bran gave Ilse the bread yesterday."), world::Moment::Day(9));
        assert_eq!(day("Bran gave Ilse the bread today."), world::Moment::Day(10));
        assert_eq!(day("Bran gave Ilse the bread."), world::Moment::Unknown);
        // Yesterday of the first day has no day before it: refused, not taken as today.
        let first = Hearing { now: GameTime(0), ..hearing(&k) };
        assert!(normalise(&read("Bran gave Ilse the bread yesterday."), &first).is_err());
    }

    #[test]
    fn a_name_not_met_is_refused() {
        assert_eq!(refusal("Bran gave Mira the bread."), "name");
        let k = known;
        let heard = normalise(&read("Bran gave Ilse the bread."), &hearing(&k)).expect("kept");
        assert_eq!(heard.held.claim.gist().agent, world::Who::Person(BRAN));
    }

    #[test]
    fn hearsay_is_discounted_once() {
        let k = known;
        let h = hearing(&k);
        let report = |certainty: Certainty| {
            let mut r = read("Ilse said Bran gave Ilse the bread.");
            r.certainty = certainty;
            normalise(&r, &h).expect("kept").held.confidence
        };
        let sure = Unit((pct(45) - pct(8)) as u16);
        // Heard is the reader's discount for reported speech, taken once: as sure as the base says.
        assert_eq!(report(Certainty::Sure), sure);
        assert_eq!(report(Certainty::Heard), sure);
        // Doubt beyond the report is still taken: a fifth for Think, two fifths for Guess.
        assert_eq!(report(Certainty::Think), Unit(((pct(45) - pct(8)) * 4 / 5) as u16));
        assert_eq!(report(Certainty::Guess), Unit(((pct(45) - pct(8)) * 3 / 5) as u16));
        // A telling said first-hand keeps its two fifths for "Heard": the reader gives it no discount of its own.
        let mut told = read("Bran gave Ilse the bread.");
        told.certainty = Certainty::Heard;
        assert_eq!(normalise(&told, &h).expect("kept").held.confidence, Unit((pct(70) * 3 / 5) as u16));
    }

    #[test]
    fn stock_is_not_a_claim() {
        assert_eq!(refusal("Bran has 3 loaves."), "stock");
        assert_eq!(refusal("The bread costs 2 coins."), "stock");
    }

    /// A listener who was told the line, through the door of `know`, with the given trust in the teller.
    fn told_to_listener(text: &str, trust: i8) -> Minds {
        let k = known;
        let h = Hearing { trust, ..hearing(&k) };
        let mut minds = Minds::new(6);
        let heard = normalise(&read(text), &h).expect("kept");
        minds.hear_held(LISTENER, heard.held, h.now);
        minds
    }

    fn asked(minds: &Minds, text: &str) -> Option<(Content, Certainty)> {
        let k = known;
        recall_plan(&read(text), &hearing(&k), minds)
    }

    #[test]
    fn persons_are_resolved_when_kept() {
        let k = known;
        let heard = normalise(&read("I gave you the bread yesterday."), &hearing(&k)).expect("kept");
        let view = heard.held.claim.gist();
        // "I" is the one who spoke (the player), "you" the listener (the villager): people, not roles.
        assert_eq!(view.agent, world::Who::Person(SPEAKER));
        assert_eq!(view.patient, world::Who::Person(LISTENER));
        assert_eq!(view.time, world::Moment::Day(9));
    }

    #[test]
    fn recall_speaks_from_the_listeners_side() {
        let minds = told_to_listener("I gave you the bread yesterday.", 0);
        let (c, certainty) = asked(&minds, "Did I give you the bread yesterday?").expect("answered");
        // The asker is "you" to the villager, the villager "me".
        assert_eq!(c.agent, Arg::Addressee);
        assert_eq!(c.patient, Arg::Speaker);
        assert_eq!(c.time, Time::Yesterday);
        assert_eq!(certainty, Certainty::Think);
    }

    #[test]
    fn recall_keeps_the_past_tense() {
        let minds = told_to_listener("I gave you the bread yesterday.", 0);
        // Asked with no day: the answer is still past, and says yesterday as the day told.
        let (c, _) = asked(&minds, "Did I give you the bread?").expect("answered");
        assert_eq!(c.pred, Concept::Give);
        assert_eq!(c.time, Time::Yesterday);
    }

    #[test]
    fn a_questions_past_with_no_day_still_finds_the_dated_memory() {
        let minds = told_to_listener("I gave you the bread yesterday.", 0);
        let r = read("Did I give you the bread?");
        assert!(r.utt.content.as_ref().is_some_and(|c| c.frame.is_some() || c.pred == Concept::Give));
        assert!(recall_plan(&r, &hearing(&known), &minds).is_some());
    }

    #[test]
    fn recall_names_the_third_person() {
        let minds = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
        let (c, _) = asked(&minds, "Did Bran give Ilse the bread yesterday?").expect("answered");
        // Neither is the asker nor the listener: they keep the names the question gave.
        assert_eq!(c.agent, Arg::Name("Bran".into()));
        assert_eq!(c.patient, Arg::Name("Ilse".into()));
        assert_eq!(c.time, Time::Yesterday);
    }

    #[test]
    fn a_held_claim_is_answered() {
        let minds = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
        let (content, certainty) = asked(&minds, "Did Bran give Ilse the bread yesterday?").expect("answered");
        assert_eq!(certainty, Certainty::Think);
        assert_eq!(content.pred, Concept::Give, "the answer says the question's content");
        // Told to someone else, nothing is held by this listener.
        assert!(asked(&Minds::new(6), "Did Bran give Ilse the bread yesterday?").is_none());
    }

    #[test]
    fn a_covering_claim_is_answered() {
        // A telling with a day covers the question with no day ("Did Bran give Ilse the bread?").
        let minds = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
        assert!(asked(&minds, "Did Bran give Ilse the bread?").is_some());
        // A question with another day is not covered: it is "I don't know".
        assert!(asked(&minds, "Did Bran give Ilse the bread today?").is_none());
    }

    #[test]
    fn nothing_held_is_still_dont_know() {
        let minds = told_to_listener("Ilse gave Bran the bread yesterday.", 0);
        assert!(asked(&minds, "Did Bran give Ilse the bread yesterday?").is_none());
        assert!(asked(&Minds::new(6), "Did Bran give Ilse the bread?").is_none());
        // A question that is no claim (an open question) is not recalled here.
        assert!(asked(&minds, "Who gave Ilse the stone?").is_none());
    }

    #[test]
    fn certainty_follows_confidence() {
        let sure = told_to_listener("Bran gave Ilse the bread yesterday.", 100);
        assert_eq!(asked(&sure, "Did Bran give Ilse the bread yesterday?").map(|a| a.1), Some(Certainty::Sure));
        let think = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
        assert_eq!(asked(&think, "Did Bran give Ilse the bread yesterday?").map(|a| a.1), Some(Certainty::Think));
        let guess = told_to_listener("Bran gave Ilse the bread yesterday.", -100);
        assert_eq!(asked(&guess, "Did Bran give Ilse the bread yesterday?").map(|a| a.1), Some(Certainty::Guess));
    }

    // --- 3S8e: the whole, through the town's own speech (lingua.md 13.7, section 4) ---

    /// A town of `seed`, its inn's host at work in the inn, and the player at the host's counter: the set-up of
    /// the speech tests, with organic speech.
    fn counter(seed: u64) -> (Sim, Society, Board, Life, PersonId, PersonId) {
        let h = Unit::HALF;
        let persona = Persona {
            sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
            temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        };
        let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
        let board = Board::on_square(&world);
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
        let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
        let player = PersonId(world.people.len() as u32);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        for _ in 0..(24 * 60) {
            if sim.bodies()[host.index()].inside == Some(inn) {
                break;
            }
            sim.advance(60);
        }
        stand_by(&sim, &mut life, host, player);
        (sim, soc, board, life, host, player)
    }

    /// The player at two tiles from `host`, where the host stands now.
    fn stand_by(sim: &Sim, life: &mut Life, host: PersonId, player: PersonId) {
        let at = crate::speech::resident_stands(sim)[host.index()];
        life.set_visitors(vec![Stand { who: player, place: at.place, tile: world::Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    }

    /// Lets game seconds pass, a second at a time, and returns the replies spoken.
    fn pass(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life, seconds: u32) -> Vec<Spoken> {
        let mut out = Vec::new();
        for _ in 0..seconds {
            sim.advance(1);
            let mut cx = Ctx { sim: &mut *sim, soc: &mut *soc, board: &mut *board };
            life.tick(&mut cx);
            out.extend(life.take_speech().into_iter().map(|s| s.0));
        }
        out
    }

    /// The player says `text` to `to`, and the replies to the player within the wait.
    fn say_to(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life, player: PersonId, to: PersonId, text: &str) -> Vec<Spoken> {
        let id = life.chat.fresh_id();
        let from = life.chat().visitors()[0];
        let u = Utter { id, speaker: player, from, text: text.to_string(), volume: Volume::Say, to: Some(to) };
        let mut cx = Ctx { sim: &mut *sim, soc: &mut *soc, board: &mut *board };
        life.say(u, &mut cx);
        pass(sim, soc, board, life, 14).into_iter().filter(|s| s.utter.to == Some(player)).collect()
    }

    #[test]
    fn a_fact_told_to_a_villager_comes_back() {
        for seed in 1..=3u64 {
            let (mut sim, mut soc, mut board, mut life, host, player) = counter(seed);
            let other = PersonId((host.0 + 1) % sim.world().people.len() as u32);
            soc.minds.adjust(host, other, 60, 0, 0);
            let name = sim.world().people[other.index()].name.split_whitespace().next().expect("a name").to_string();
            // Told today, and asked the same day: the question has no day, so the telling covers it.
            say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, &format!("I gave {name} the bread today."));
            let asked = format!("Did I give {name} the bread?");
            let first = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, &asked);
            let first = first.first().unwrap_or_else(|| panic!("seed {seed}: the host answers"));
            assert_eq!(first.plan.utt.act, Act::Assert, "seed {seed}: {first:?}");
            assert_ne!(first.plan.certainty, Certainty::DontKnow, "seed {seed}: it is recalled: {first:?}");
            // A day later, asked again: the same answer, with the host brought back to the counter.
            pass(&mut sim, &mut soc, &mut board, &mut life, 24 * 60 * 60);
            stand_by(&sim, &mut life, host, player);
            let later = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, &asked);
            let later = later.first().unwrap_or_else(|| panic!("seed {seed}: the host answers a day later"));
            assert_ne!(later.plan.certainty, Certainty::DontKnow, "seed {seed}: still recalled a day later: {later:?}");
            // A person never told of is still "I don't know".
            let unknown = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Did I give Mira the bread?");
            assert!(!unknown.is_empty() && unknown.iter().all(|s| s.plan.certainty == Certainty::DontKnow), "seed {seed}: {unknown:?}");
        }
    }

    #[test]
    fn message_never_stored() {
        let k = known;
        let h = hearing(&k);
        let heard = normalise(&read("Ilse said Bran gave Ilse the bread yesterday."), &h).expect("kept");
        // The claim keeps the narrow message: no source, no tense, no names, the header of a telling.
        let msg = heard.held.claim.message();
        assert_eq!(msg.act, mcl::Act::Assert);
        assert_eq!(msg.certainty, mcl::Certainty::Sure);
        assert_eq!(msg.source, Source::None);
        assert!(msg.names.is_empty());
        assert_eq!(msg.speaker, Ent::Speaker);
        assert_eq!(msg.addressee, Ent::Addressee);
        assert!(msg.nodes.iter().all(|n| !matches!(n, Node::Op { .. } | Node::En(Ent::Name(_)))));
    }

    #[test]
    fn wide_hear_keeps_origin_trade_liking_and_need_scaled_by_listening() {
        let k = |name: &str| match name {
            "Mara" => Some(ILSE),
            _ => known(name),
        };
        let h = hearing(&k);
        let lines = [
            "I come from the coast.",
            "I am a carpenter.",
            "I like fish.",
            "I need an axe.",
            "Mara sells bread.",
            "Mara has two loaves.",
        ];
        for line in lines {
            let r = read(line);
            assert!(normalise(&r, &h).is_err(), "narrow hear must still refuse {line:?}");
            let hi = normalise_with(&r, &h, true, 80).unwrap_or_else(|e| panic!("{line:?} refused: {e:?}"));
            let lo = normalise_with(&r, &h, true, 40).unwrap_or_else(|e| panic!("{line:?} refused at 40: {e:?}"));
            assert!(hi.held.claim.is_wide(), "{line:?} should be a wide claim");
            assert_eq!(hi.held.teller, Some(SPEAKER));
            let base = pct(70);
            let want_hi = Unit(((base * (40 + 80 * 60 / 100)) / 100) as u16);
            let want_lo = Unit(((base * (40 + 40 * 60 / 100)) / 100) as u16);
            assert_eq!(hi.held.confidence, want_hi, "{line:?} at listening 80");
            assert_eq!(lo.held.confidence, want_lo, "{line:?} at listening 40");
            assert!(lo.held.confidence < hi.held.confidence, "{line:?}");
        }
    }

    // --- taking up a request by speech (docs/lingua.md 22.14) ---

    /// `counter(1)` with every organic switch on and the host's request up: kill the boar for 13 coins.
    fn request_up() -> (Sim, Society, Board, Life, PersonId, PersonId) {
        let (sim, mut soc, mut board, mut life, host, player) = counter(1);
        life.set_organic(crate::features::Organic::all());
        assert!(sim.trouble().is_some(), "the boar is up");
        let mut sim = sim;
        let want = Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
        {
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            life.post_request(host, want, 13, 0, &mut cx);
        }
        (sim, soc, board, life, host, player)
    }

    fn words(spoken: &[Spoken]) -> Vec<String> {
        spoken.iter().map(|s| s.utter.text.clone()).collect()
    }

    /// The same person weighs the same taker the same, said or taken from the menu: twin towns, one by each way.
    fn menu_answer(ask: u16) -> (crate::Answer, u16) {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.take_up(player, host, 1, ask, crate::Cause::None, &mut cx)
    }

    #[test]
    fn a_line_of_taking_up_is_agreed_and_written() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 13 coins.");
        let t = life.request(1).and_then(|r| r.terms_of(player)).copied().unwrap_or_else(|| panic!("no terms: {:?}", words(&said)));
        assert_eq!((t.with, t.answer, t.reward), (host, crate::Answer::Agree, 13), "{:?}", words(&said));
        assert_eq!(menu_answer(13), (t.answer, t.reward), "the menu gives the same terms on a twin town");
        let text = words(&said).join(" ");
        assert!(text.contains("13 coins"), "{text}");
    }

    #[test]
    fn a_counter_is_accepted_by_yes() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 40 coins.");
        let t = life.request(1).and_then(|r| r.terms_of(player)).copied().unwrap_or_else(|| panic!("no terms: {:?}", words(&said)));
        let (answer, reward) = (t.answer, t.reward);
        assert_eq!(answer, crate::Answer::Counter, "{:?}", words(&said));
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Yes.");
        let t = life.request(1).and_then(|r| r.terms_of(player)).copied().expect("terms");
        assert_eq!((t.answer, t.reward), (crate::Answer::Agree, reward));
    }

    #[test]
    fn a_yes_after_another_question_accepts_nothing() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 40 coins.");
        assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.answer), Some(crate::Answer::Counter));
        // another question is asked and answered: the counter is no longer the last thing said
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "What is your name?");
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Yes.");
        assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.answer), Some(crate::Answer::Counter), "nothing was accepted");
    }

    #[test]
    fn one_who_backs_nothing_takes_nothing_up() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        let other = PersonId((host.0 + 1) % 16);
        assert!(!life.request(1).expect("request").backs(other));
        // the player stands by another resident, who backs nothing
        let at = crate::speech::resident_stands(&sim)[other.index()];
        life.set_visitors(vec![Stand { who: player, place: at.place, tile: world::Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, other, "I will kill the boar for 13 coins.");
        assert!(life.request(1).is_some_and(|r| r.terms.is_empty()), "nothing written");
    }

    #[test]
    fn no_open_request_means_no_terms() {
        let (mut sim, mut soc, mut board, mut life, host, player) = counter(1);
        life.set_organic(crate::features::Organic::all());
        let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 13 coins.");
        assert!(life.requests().is_empty());
        assert!(!words(&said).join(" ").contains("pay"), "{:?}", words(&said));
    }

    #[test]
    fn a_question_or_a_report_takes_up_nothing() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        for line in ["If I kill the boar, will you pay me?", "Tom said he will kill the boar.", "Will you kill the boar for 13 coins?"] {
            say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
            assert!(life.request(1).is_some_and(|r| r.terms.is_empty()), "{line}");
        }
    }

    #[test]
    fn a_bond_noted_by_the_chat_is_written_at_the_tick() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        let before = soc.minds.relation(host, player);
        life.chat.note_bond(host, player, 0, 5, 7);
        pass(&mut sim, &mut soc, &mut board, &mut life, 2);
        let after = soc.minds.relation(host, player);
        assert_eq!((after.liking - before.liking, after.trust - before.trust), (5, 7));
    }

    // --- the author knows the request (packet Z3) ---

    fn boar_wish() -> Claim {
        Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)))
    }

    /// What `who` holds of the wish and what they remember of posting.
    fn knows_posting(life: &Life, soc: &Society, who: PersonId) -> (bool, bool) {
        let remembered = life.chat.memory().of(who).iter().any(|m| m.kind == crate::memory::Kind::Deed && m.ev == crate::memory::Ev::Did && m.msg.spell().contains("Post"));
        let held = soc.minds.held_of(who).iter().any(|h| h.evidence == world::Evidence::Own && h.claim.gist().verb == "Kill");
        (remembered, held)
    }

    #[test]
    fn the_author_and_a_backer_know_they_posted() {
        let (mut sim, mut soc, mut board, mut life, host, _) = request_up();
        assert_eq!(knows_posting(&life, &soc, host), (true, true), "the author");
        let other = PersonId((host.0 + 1) % 16);
        assert_eq!(knows_posting(&life, &soc, other), (false, false));
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.post_request(other, boar_wish(), 5, 0, &mut cx);
        assert_eq!(knows_posting(&life, &soc, other), (true, true), "a backer");
    }

    #[test]
    fn with_intent_off_nothing_is_written_of_a_posting() {
        let (mut sim, mut soc, mut board, mut life, host, _) = counter(1);
        let before = soc.minds.held_of(host).len();
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.post_request(host, boar_wish(), 13, 0, &mut cx);
        assert_eq!(life.requests().len(), 1);
        assert_eq!(knows_posting(&life, &soc, host), (false, false));
        assert_eq!(soc.minds.held_of(host).len(), before);
    }

    fn ground<'a>(sim: &'a Sim, soc: &'a Society, life: &'a Life, projects: &'a crate::project::Projects) -> crate::speech::Ground<'a> {
        crate::speech::Ground { sim, soc, living: None, projects, stands: crate::speech::resident_stands(sim), quote: None, requests: life.requests() }
    }

    fn content(pred: Concept, agent: Arg, thing: Arg) -> lingua::english::Content {
        let mut c = lingua::english::Content::new(pred);
        c.agent = agent;
        c.thing = thing;
        c
    }

    #[test]
    fn the_notice_and_its_reward_are_answered_from_the_book() {
        use crate::answers::takeup::{reply_posted, Ask};
        let (sim, soc, _, life, host, player) = request_up();
        let projects = crate::project::Projects::new();
        let g = ground(&sim, &soc, &life, &projects);
        let thing = |c| Arg::Thing { concept: c, det: lingua::english::Det::A, referent: None };
        let post = content(Concept::Post, Arg::Addressee, thing(Concept::Notice));
        let reward = content(Concept::Be, thing(Concept::Reward), Arg::Asked);
        let ask = |me| Ask { me, asker: player, now: sim.now(), reg: lingua::english::Register::Plain, g: &g, again: None };
        let plan = reply_posted(&ask(host), Act::AskIf, &post).expect("the author answers");
        let said = plan.utt.content.clone().expect("a clause");
        assert_eq!((said.pred, said.coins), (Concept::Kill, None), "yes, with the work");
        let news = crate::answers::news::Ask { me: host, asker: player, now: sim.now(), reg: lingua::english::Register::Plain, g: &g, mentioned: &[] };
        let pay = crate::answers::news::job_pay(&news, &plan).and_then(|p| p.utt.content).expect("the second part");
        assert_eq!((pay.pred, pay.coins), (Concept::Pay, Some(13)), "and what the job pays");
        let said = reply_posted(&ask(host), Act::AskWh(lingua::english::Wh::What), &reward).and_then(|p| p.utt.content).expect("the reward");
        assert_eq!((said.pred, said.coins), (Concept::Pay, Some(13)));
        let other = PersonId((host.0 + 1) % 16);
        let said = reply_posted(&ask(other), Act::AskIf, &post).expect("another answers");
        assert!(said.utt.content.is_some_and(|c| c.pred == Concept::Post && c.neg), "one who posted none did not post");
        let said = reply_posted(&ask(other), Act::AskWh(lingua::english::Wh::What), &reward).expect("another answers");
        assert_eq!(said.certainty, Certainty::DontKnow, "one who backs none knows no reward");
    }

    #[test]
    fn work_is_the_request_one_backs_then_the_one_a_known_person_backs() {
        let (sim, mut soc, _board, life, host, player) = request_up();
        let me = PersonId((host.0 + 2) % 16);
        soc.minds.adjust(me, host, 60, 0, 0);
        let projects = crate::project::Projects::new();
        let g = ground(&sim, &soc, &life, &projects);
        let tr = crate::reply::Trade { intent: true, ..crate::reply::Trade::OLD };
        let said = crate::reply::work_step(me, player, &g, &tr, lingua::english::Register::Plain).and_then(|p| p.utt.content).expect("work");
        let name = sim.world().people[host.index()].name.clone();
        assert_eq!((said.pred, said.agent), (Concept::Need, Arg::Name(name)), "another resident needs help");
        let mine = crate::reply::work_step(host, player, &g, &tr, lingua::english::Register::Plain).and_then(|p| p.utt.content).expect("work");
        assert_eq!((mine.pred, mine.coins), (Concept::Kill, None), "the one who backs it says its work");
        let news = crate::answers::news::Ask { me: host, asker: player, now: sim.now(), reg: lingua::english::Register::Plain, g: &g, mentioned: &[] };
        let pay = crate::answers::news::job_pay(&news, &crate::answers::news::request_work(&news).expect("work")).and_then(|p| p.utt.content).expect("its reward");
        assert_eq!(pay.coins, Some(13), "and, as the second part, its reward");
    }

    // --- the deed reported (packet Z4) ---

    #[test]
    fn a_taker_who_reports_the_deed_is_thanked_and_the_request_is_done() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 13 coins.");
        assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.answer), Some(crate::Answer::Agree));
        // the word alone is no proof while the boar troubles the town (`plausible`): the taker carries its meat
        soc.goods[player.index()].add(world::items::Item::Meat, 1);
        let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I killed the boar.");
        let text = words(&said).join(" ");
        assert!(text.contains("pay") && text.contains("13"), "thanked, with the sum: {text}");
        // the claim is held, and the settling gives the request done
        let deed = life.request(1).expect("request").deed_by(player);
        assert!(soc.minds.held_of(host).iter().any(|h| crate::claims::does(&h.claim, &deed)), "the report is held");
        // the book settles at the next tick of the people, within five game minutes
        pass(&mut sim, &mut soc, &mut board, &mut life, 305);
        assert!(life.request(1).is_some_and(|r| r.done.is_some()), "done and known");
    }

    #[test]
    fn one_who_took_nothing_up_is_thanked_without_a_sum() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I killed the boar.");
        let text = words(&said).join(" ");
        assert!(!text.contains("pay") && !text.contains("13"), "no sum: {text}");
    }

    #[test]
    fn a_deed_still_to_do_or_asked_about_is_not_thanked() {
        for line in ["I will kill the boar.", "Did I kill the boar?"] {
            let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
            let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
            let text = words(&said).join(" ");
            assert!(!text.to_lowercase().contains("thank"), "{line}: {text}");
        }
    }

    #[test]
    fn meat_receipt_waits_for_the_adapter_and_preserves_delivery() {
        use crate::speech::{DeedOutcome, MeatRefusal};
        for moved in [false, true] {
            let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
            life.set_lab(true);
            soc.goods[player.index()].add(world::items::Item::Meat, 1);
            say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "You can have the meat.");
            let mut queue = life.take_meat_orders();
            assert_eq!(queue.len(), 1);
            let order = queue.pop().unwrap();
            assert_eq!((order.giver, order.taker), (player, host));
            assert!(life.take_meat_orders().is_empty());
            let mut traces = life.take_deed_trace();
            assert_eq!(traces.len(), 1);
            let mut expected = traces.pop().unwrap();
            assert_eq!(expected.outcome, DeedOutcome::Queued);
            let result = if moved { Ok(()) } else { Err(MeatRefusal::NotDone) };
            assert!(life.settle_meat_gift(order.id, result));
            expected.outcome = if moved { DeedOutcome::Applied } else { DeedOutcome::Rejected };
            expected.why = result.err();
            assert_eq!(life.take_deed_trace(), vec![expected]);
        }
    }

    // --- the meat held out (packet Z5) ---

    #[test]
    fn meat_held_out_by_one_who_carries_it_is_taken_through_a_deed() {
        for line in ["Do you want the meat?", "You can have the meat."] {
            let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
            say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
            assert!(life.take_meat_gifts().is_empty(), "{line}: nothing to give without the meat");
            soc.goods[player.index()].add(world::items::Item::Meat, 1);
            let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
            let gifts = life.take_meat_gifts();
            if line == "Do you want the meat?" {
                assert!(gifts.is_empty(), "a question alone cannot transfer the meat");
            } else {
                assert_eq!(gifts, vec![(player, host)], "{line}: {:?}", words(&said));
            }
        }
    }

    #[test]
    fn i_can_do_it_after_the_work_line_takes_the_request_up() {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Do you have any jobs?");
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I can do it.");
        assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.with), Some(host), "taken up");
    }

    #[test]
    fn a_told_kill_is_not_followed_by_what_the_job_pays() {
        use crate::answers::news::{job_pay, Ask};
        let (sim, soc, _, life, host, player) = request_up();
        let projects = crate::project::Projects::new();
        let g = ground(&sim, &soc, &life, &projects);
        let news = Ask { me: host, asker: player, now: sim.now(), reg: lingua::english::Register::Plain, g: &g, mentioned: &[] };
        let told = lingua::english::say::Say::new(Act::Assert, Concept::Kill).agent(lingua::english::say::Np::Unknown)
            .patient(lingua::english::say::Np::The(Concept::Boar)).verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None).plan();
        assert!(job_pay(&news, &told).is_none());
        let work = crate::answers::news::request_work(&news).expect("work line");
        assert!(job_pay(&news, &work).is_some());
    }
}
