//! What is heard is kept (docs/lingua.md 13.7, step 3S8b): the normaliser from the listener's
//! reading of a line to the `Held` that its memory takes. Pure: no caller yet (3S8c calls it),
//! and the reader's message is never stored, only the narrow claim that `Claim::try_from_message`
//! accepts.
use kernel::{GameTime, PersonId, Unit};
use know::claim::Claim;
use know::Held;
use lingua::acts::Act;
use lingua::marks::{Certainty, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Content, Reading};
use know::Minds;
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{self, Attrs, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense};
use world::Evidence;

mod fill;
pub(crate) mod spots;
mod when;

pub(crate) use fill::{filled, point_at};
use when::when_with;

/// What the listener's language makes of a reading as a message.
fn reading_to_mcl(r: &Reading) -> (Message, lingua::speech_plan::Lost) {
    crate::speech::default_tongue().heard(r)
}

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
    /// The places of the town, which everybody knows by name.
    pub places: &'a [world::Place],
    /// How likely the claim is to the listener, in percent (`plausible.rs`); `None` is the old reckoning, by trust alone.
    pub likely: Option<&'a dyn Fn(&Claim) -> u8>,
}

/// A line that is kept: the claim, and the person it was reported through, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heard {
    pub held: Held,
    pub via_said: Option<PersonId>,
}

/// Why a line is refused, as a type: one variant for each of `REASONS`, in the same order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    DontKnow, Act, Stock, Lost, Via, Wish, Condition, Asked, Name, Place, Future, Time,
    Modality, Header, Source, Shape, Concept, Attribute, Role, Participant, Thing, Certainty, Depth,
}

impl Why {
    /// Every variant, in the order of `REASONS`.
    pub const ALL: [Why; 23] = [
        Why::DontKnow, Why::Act, Why::Stock, Why::Lost, Why::Via, Why::Wish, Why::Condition, Why::Asked, Why::Name,
        Why::Place, Why::Future, Why::Time, Why::Modality, Why::Header, Why::Source, Why::Shape, Why::Concept,
        Why::Attribute, Why::Role, Why::Participant, Why::Thing, Why::Certainty, Why::Depth,
    ];

    /// The code of the reason, as `REASONS` lists it (what `Refused::reason` and `Kept::Refused` carry).
    pub fn code(self) -> &'static str {
        REASONS[self as usize]
    }

    /// The reason a code of `REASONS` stands for: the codes `know` gives for a message it cannot hold are among them;
    /// any other is a shape the town cannot hold.
    fn of_code(code: &str) -> Why {
        Why::ALL.into_iter().find(|w| w.code() == code).unwrap_or(Why::Shape)
    }
}

/// A line that is not kept, with the reason from `REASONS` (`reason`) and the same reason as a type (`why`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub reason: &'static str,
    pub why: Why,
}

fn refuse(why: Why) -> Refused {
    Refused { reason: why.code(), why }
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
    line_claims(r, h, wide, listening, false)
}

/// [`normalise_line`] with the deed named for what it amounts to (`wrongdoing.rs`, switch `appraise`): the claim kept of
/// "I took two coins." is the theft.
pub(crate) fn normalise_deed_line(r: &Reading, h: &Hearing, wide: bool, listening: u8) -> Result<Vec<Heard>, Refused> {
    line_claims(r, h, wide, listening, true)
}

fn line_claims(r: &Reading, h: &Hearing, wide: bool, listening: u8, deed: bool) -> Result<Vec<Heard>, Refused> {
    let (mut message, lost) = reading_to_mcl(r);
    if deed {
        let whose = crate::wrongdoing::Whose { places: h.places, ..Default::default() };
        message = crate::wrongdoing::normalised(&message, h.speaker, h.listener, whose);
    }
    let has_loss = !lost.0.is_empty();
    if let Some(roots) = wide.then(|| schedule_roots(&message)).flatten() {
        return roots.into_iter().map(|root| normalise_message(r, h, wide, listening, &message, has_loss, Some(root))).collect();
    }
    normalise_message(r, h, wide, listening, &message, has_loss, None).map(|heard| vec![heard])
}

fn normalise_message(r: &Reading, h: &Hearing, wide: bool, listening: u8, m: &Message,
    has_loss: bool, component: Option<usize>) -> Result<Heard, Refused> {
    if r.certainty == Certainty::DontKnow {
        return Err(refuse(Why::DontKnow));
    }
    let reported = m.act == mcl::Act::Report;
    let act_ok = if wide {
        matches!(m.act, mcl::Act::Assert | mcl::Act::Report | mcl::Act::Promise | mcl::Act::Offer)
    } else {
        reported || m.act == mcl::Act::Assert
    };
    if !act_ok {
        return Err(refuse(Why::Act));
    }
    // Who said it, and the event it is about: a report is the proposition inside its `Says`.
    let (root, via, hops, evidence, base) = match m.nodes.first() {
        Some(Node::Op { op: Op::Says, args }) if reported && args.len() == 2 => {
            let Some(via) = holder(m, args[0], h) else { return Err(refuse(Why::Via)) };
            // What a person thinks a third thinks or says is a third level of telling: not carried (the reader refuses the nested
            // opinion; a nested report is refused here, with its reason).
            if matches!(m.nodes.get(usize::from(args[1].0)), Some(Node::Op { op: Op::Says | Op::Believes | Op::Knows, .. })) {
                return Err(refuse(Why::Depth));
            }
            // An opinion ("Alta thinks Tom stole the bread."): held as an opinion of the holder, told by the speaker, never as a fact.
            let kind = if r.certainty == Certainty::Guess { Evidence::Opinion } else { Evidence::Hearsay };
            (usize::from(args[1].0), Some(via), 2u8, kind, 45)
        }
        Some(_) if !reported => (0, None, 1u8, Evidence::Told, 70),
        _ => return Err(refuse(Why::Act)),
    };
    let root = component.unwrap_or(root);
    if !wide && is_stock(m, root) {
        return Err(refuse(Why::Stock));
    }
    // "He gave Ilse the bread." with no one spoken of: who did it is not known, and a claim about nobody is not held
    let nobody = r.utt.content.as_ref().is_some_and(|c| [&c.agent, &c.patient, &c.thing].iter().any(|a| matches!(a, lingua::say::Arg::Third(_))));
    // A gift whose giver the line never names ("He gave" with no one spoken of) is a claim about nobody too.
    let giverless = r.utt.content.as_ref().is_some_and(|c| c.pred == lingua::concepts::Concept::Give
        && matches!(c.agent, lingua::say::Arg::Unknown | lingua::say::Arg::None));
    if has_loss || nobody || giverless {
        return Err(refuse(Why::Lost));
    }
    let mut nodes = m.nodes.clone();
    if root != 0 {
        nodes[0] = nodes.get(root).cloned().ok_or(refuse(Why::Shape))?;
    }
    let live = reachable(&nodes);
    // "I" in a report is the one reported, "you" is the listener; names become the people the
    // listener knows.
    let me = via.unwrap_or(h.speaker);
    // the owners of the homes that became places: nothing points at them any more
    let mut gone: Vec<NodeId> = Vec::new();
    for i in 0..nodes.len() {
        if !live[i] || gone.iter().any(|id| usize::from(id.0) == i) {
            continue;
        }
        let rewritten = match &nodes[i] {
            Node::En(Ent::Name(k)) => {
                let name = m.names.get(usize::from(*k)).ok_or(refuse(Why::Name))?;
                match (h.known)(name) {
                    Some(who) => Node::En(Ent::Person(who.0)),
                    None => Node::En(Ent::Place(spots::called(h.places, name).ok_or(refuse(Why::Name))?.0)),
                }
            }
            Node::En(Ent::Speaker) => Node::En(Ent::Person(me.0)),
            Node::En(Ent::Addressee) => Node::En(Ent::Person(h.listener.0)),
            Node::En(Ent::Asked) => return Err(refuse(Why::Asked)),
            // "something": a thing that is not said
            // "somebody", "something": who or what is not said
            Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })
                if qualities.is_empty() && matches!(legend::name_of(*concept), "Thing" | "Person") => Node::En(Ent::Unknown),
            Node::En(Ent::Desc { concept, count: None, qualities, of, given: true }) if qualities.is_empty() => {
                let Some(place) = spots::described(h.places, m, *concept, *of) else { continue };
                gone.extend(*of);
                Node::En(Ent::Place(place.0))
            }
            Node::Op { op, .. } => return Err(refuse(if i == 0 && *op == Op::Wants { Why::Wish } else { Why::Condition })),
            _ => continue,
        };
        nodes[i] = rewritten;
    }
    if live.iter().enumerate().any(|(i, &l)| l && i != 0 && matches!(nodes[i], Node::Ev { .. })) {
        return Err(refuse(Why::Shape));
    }
    let Some(Node::Ev { concept, roles, attrs }) = nodes.first().cloned() else { return Err(refuse(Why::Shape)) };
    let ev_name = legend::name_of(concept);
    // "There is a boar around here.": a place the line does not name is no place; the claim keeps what is there.
    let mut roles = roles;
    if wide && ev_name == "Be" && !roles.iter().any(|(r, _)| *r == Role::Quality) {
        for (role, id) in &mut roles {
            if *role == Role::Place && matches!(nodes.get(usize::from(id.0)), Some(Node::En(Ent::Unknown))) {
                *role = Role::Quality;
            }
        }
    }
    let mod_ok = attrs.modality == Modality::None
        || (wide
            && ((m.act == mcl::Act::Promise && attrs.modality == Modality::Intend)
                || (m.act == mcl::Act::Offer && attrs.modality == Modality::Can)));
    if !mod_ok {
        return Err(refuse(Why::Modality));
    }
    for (role, id) in &roles {
        let node = nodes.get(usize::from(id.0)).ok_or(refuse(Why::Shape))?;
        match role {
            Role::Agent | Role::Patient | Role::Recipient | Role::Source | Role::Goal => {
                if let Node::En(Ent::Desc { concept: dc, .. }) = node {
                    let allow_wide_person =
                        wide && *role == Role::Patient && matches!(ev_name, "Be" | "Know" | "Like");
                    if !allow_wide_person
                        && legend::get(*dc).is_some_and(|e| matches!(e.class, Class::Person | Class::Trade))
                    {
                        return Err(refuse(Why::Name));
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
                    return Err(refuse(Why::Place));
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
        let id = NodeId(u8::try_from(nodes.len()).map_err(|_| refuse(Why::Shape))?);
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
        // a state is what a clause of a stative verb implies, so a claim keeps it no more than the absent aspect
        attrs: Attrs { tense: out_tense, aspect: attrs.aspect.filter(|a| *a != mcl::Aspect::State), negative: attrs.negative, modality: out_modality },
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
    .map_err(|e| refuse(e.first().map_or(Why::Shape, |code| Why::of_code(code))))?;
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
        if crate::speech::default_tongue().switches().frame_only == Some(true) {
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
    // The tense the reader implies (a filled `now`) is no day either: the claim looked for has none of its own.
    let (mut message, lost) = reading_to_mcl(&asked);
    if let Some(Node::Ev { attrs, .. }) = message.nodes.first_mut() {
        attrs.tense = None;
    }
    let claim = normalise_message(&asked, h, false, 100, &message, !lost.0.is_empty(), None).ok()?.held.claim;
    // a wrong of its own is admitted or kept back by the query, never told here
    let held = minds.held(h.listener, &claim).filter(|x| !overmind::own_wrong(h.listener, &x.claim))?;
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
        world::Moment::Day(_) => Time::Earlier,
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
mod tests;

#[cfg(test)]
mod once;
