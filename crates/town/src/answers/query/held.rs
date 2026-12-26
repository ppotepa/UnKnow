//! Sources (2) and (3) of the one query: what the one asked believes (the beliefs of what lies beyond the town are read by
//! `believed`) and what the visitor said of themself. A belief answers as a record of the memory does: the same event,
//! every role the question gives agrees, the asked role is filled. Its tense is judged from the claim (a deed, or a thing of
//! an earlier day, answers a past question), its certainty follows the confidence and the evidence, and what came by telling
//! is said as told, with its teller. A resident does not offer its own wrong, and tells of a third person as far as the trust
//! in the asker allows (`answers::people::tells`).
use kernel::Hash64;
use know::claim::Claim;
use know::Held;
use lingua::mcl::implied::is_state;
use lingua::mcl::{Aspect, MAX_NAMES};
use world::Evidence;

use super::*;
use crate::answers::people::{tells, Tells};
use crate::answers::when::RequestedDay;
use crate::answers::Said as _;
use crate::player_facts::{Fact, Kind as FactKind};

mod stated;
pub(in crate::answers::query) use stated::denied;
use stated::told_as_now;

const HELD: u8 = 3;
const VISITOR: u8 = 5;

/// The roles whose value a question asks after: who or what it is about.
fn about_role(r: Role) -> bool {
    matches!(r, Role::Agent | Role::Patient | Role::Theme | Role::Topic)
}

/// Whether the person is the one a name gives: the full name, or the first name when this is the only person the resident knows
/// (met, or held of) by it: a name is not guessed between two.
pub(super) fn is_named(q: &Query, person: u32, name: &str) -> bool {
    let people = &q.g.sim.world().people;
    let first = |n: &str| n.split_whitespace().next().unwrap_or("").to_string();
    let hit = |n: &str| n == name || first(n) == name;
    let Some(p) = people.get(person as usize).filter(|p| hit(&p.name)) else { return false };
    if p.name == name {
        return true;
    }
    let knows = |x: &world::Person| {
        x.id == q.me || x.id == q.asker || q.g.soc.minds.relation(q.me, x.id).familiarity > 0 || crate::answers::hush::held_of(&q.g.soc.minds, q.me).any(|h| h.claim.involves(x.id))
    };
    knows(p) && people.iter().filter(|x| x.id != p.id && hit(&x.name) && knows(x)).count() == 0
}

/// Whether the resident tells this belief to the asker: what the asker told, what concerns the two who talk, what "Any news?"
/// would tell (a held deed the news can word), and what `answers::people::tells` lets be told of the third person. The one
/// resident's own wrong is told to nobody (`overmind::own_wrong`). The one rule of the query and of its refusal.
pub(crate) fn may_tell(q: &Query, h: &Held) -> bool {
    let c = &h.claim;
    if overmind::own_wrong(q.me, c) {
        return false;
    }
    // Killing a beast is no wrong: there is nothing to keep back.
    if world::About::is_hunt(c.gist()) {
        return true;
    }
    if h.teller == Some(q.asker) || c.involves(q.me) || c.involves(q.asker) || (c.doer().is_none() && c.done_to().is_none()) {
        return true;
    }
    // Home, trade, workplace and wares are public: told unless the asker is distrusted.
    let public = !c.is_deed() && c.day().is_none()
        && event(c.message()).is_some_and(|(k, _, _)| matches!(lingua::mcl::legend::name_of(k), "Live" | "Be" | "Labour" | "Sell"));
    if public {
        return tells(q.g.soc.minds.relation(q.me, q.asker).trust) != Tells::Not;
    }
    let news = crate::answers::news::Ask { me: q.me, asker: q.asker, now: q.now, reg: Register::Plain, g: q.g, mentioned: &[] };
    let as_news = u32::from(h.confidence.0) * 100 / 65_535 >= crate::answers::news::HELD_AT && crate::answers::news::event(&news, c.gist()).is_some();
    as_news || tells(q.g.soc.minds.relation(q.me, q.asker).trust) == Tells::Openly
}

/// The beliefs of the one asked that are about this town or about itself: those it tells the asker, or with `open` all of them.
pub(crate) fn beliefs<'a>(q: &'a Query, open: bool) -> impl Iterator<Item = &'a Held> + 'a {
    crate::answers::hush::held_of(&q.g.soc.minds, q.me).filter(move |h| {
        (!h.claim.beyond() || h.claim.involves(q.me)) && h.claim.asserts() && (open || may_tell(q, h))
    })
}

/// Whether the claim is of a time before now: dated (a thing that happened on a day), a deed, or said in the past. Any other
/// is a state or a standing fact, of now.
fn past_of(c: &Claim) -> bool {
    c.day().is_some() || c.is_deed() || event(c.message()).is_some_and(|(_, _, a)| matches!(a.tense, Some((Tense::Past, _))))
}

/// [`past_of`] of what is held.
fn past_held(q: &Query, h: &Held) -> bool {
    !told_as_now(q, h) && past_of(&h.claim)
}

/// Whether the claim may answer a question of this tense: a dated claim answers a past question only, an undated one a
/// present question only, none a future one.
fn fits_tense(q: &Query, attrs: &lingua::mcl::Attrs, h: &Held) -> bool {
    let c = &h.claim;
    let today = q.now.day() as u32;
    match tense(attrs) {
        Tense::Future => false,
        Tense::Now => !past_held(q, h),
        Tense::Past => past_held(q, h) && c.day().is_none_or(|d| d <= today),
    }
}

/// How sure a thing is said that someone told: by the percent they were held at.
fn certainty_by(percent: u8) -> Certainty {
    match percent {
        80.. => Certainty::Sure,
        50..=79 => Certainty::Think,
        _ => Certainty::Guess,
    }
}

/// Puts the teller into the message as its source: "You told me that ...", "Fana Haskley said that ...". False when the
/// teller cannot be named (the resident itself, an unknown person, no room for a name).
fn told_by(q: &Query, m: &mut Message, teller: PersonId) -> bool {
    if teller == q.asker {
        m.source = MSource::Told(Ent::Addressee);
        return true;
    }
    let Some(name) = (teller != q.me).then(|| q.g.sim.world().people.get(teller.index()).map(|p| p.name.clone())).flatten() else { return false };
    if m.names.len() >= MAX_NAMES {
        return false;
    }
    m.names.push(name);
    m.source = MSource::Told(Ent::Name((m.names.len() - 1) as u8));
    true
}

/// The people and places of a record by their names, as a line that names them says them: a name is said whoever knows it, a
/// bare id is said as "she" and "there". A record that has no room for another name keeps its ids.
pub(super) fn named(q: &Query, m: &mut Message) {
    let world = q.g.sim.world();
    for i in 0..m.nodes.len() {
        let name = match m.nodes[i] {
            Node::En(Ent::Person(p)) => world.people.get(p as usize).map(|x| x.name.clone()),
            Node::En(Ent::Place(p)) => world.places.iter().find(|x| x.id.0 == p).map(|x| x.name.clone()),
            _ => None,
        };
        let Some(name) = name else { continue };
        let at = match m.names.iter().position(|n| *n == name) {
            Some(at) => at,
            None if m.names.len() < MAX_NAMES => {
                m.names.push(name);
                m.names.len() - 1
            }
            None => continue,
        };
        m.nodes[i] = Node::En(Ent::Name(at as u8));
    }
}

/// A day number is not said to who did not ask when: today and yesterday stay as words, an older day goes.
pub(super) fn undate(m: &mut Message, today: u64) {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return };
    let Some(at) = roles.iter().find(|(r, _)| *r == Role::Time).map(|(_, id)| usize::from(id.0)) else { return };
    let Some(Node::Nu { n, coins: false }) = m.nodes.get(at) else { return };
    match today.saturating_sub(u64::from(*n)) {
        ago @ (0 | 1) => {
            let time = if ago == 0 { lingua::marks::Time::Today } else { lingua::marks::Time::Yesterday };
            let _ = crate::answers::day::set_time(m, &time);
        }
        _ => {
            if let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() {
                roles.retain(|(r, _)| *r != Role::Time);
            }
            *m = m.canonical();
        }
    }
}

/// A numbered day of a record is said as a day counted from today, and what was done before today in the past.
pub(super) fn day_counted(m: &mut Message, today: u64) {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return };
    let done = !is_state(*concept);
    let Some(at) = roles.iter().find(|(r, _)| *r == Role::Time).map(|(_, id)| usize::from(id.0)) else { return };
    let Some(Node::Nu { n, coins: false }) = m.nodes.get(at) else { return };
    let ago = today.saturating_sub(u64::from(*n));
    let time = match ago {
        0 => lingua::marks::Time::Today,
        1 => lingua::marks::Time::Yesterday,
        _ => u8::try_from(ago).map_or(lingua::marks::Time::Earlier, lingua::marks::Time::Ago),
    };
    let _ = crate::answers::day::set_time(m, &time);
    if let (true, Some(Node::Ev { attrs, .. })) = (ago > 0 && done, m.nodes.first_mut()) {
        attrs.tense = Some((Tense::Past, None));
        attrs.aspect = None;
    }
}

/// The record of a belief as it is said: with a tense (a past of a deed, a present of a state) and, when it came by
/// telling, its teller.
pub(crate) fn found_of(q: &Query, h: &Held, concept: MConcept) -> Found {
    let mut message = h.claim.message().clone();
    if told_as_now(q, h) {
        if let Some(Node::Ev { roles, .. }) = message.nodes.first_mut() {
            roles.retain(|(r, _)| *r != Role::Time);
        }
        message = message.canonical();
    }
    let past = past_held(q, h);
    if let Some(Node::Ev { attrs, .. }) = message.nodes.first_mut() {
        attrs.tense = Some((if past { Tense::Past } else { Tense::Now }, None));
        if !past && is_state(concept) {
            attrs.aspect = Some(Aspect::State);
        }
    }
    let by_telling = matches!(h.evidence, Evidence::Told | Evidence::Hearsay);
    // "Elna told me that Elna stole": one who told of their own deed is not said twice, the ground keeps them
    let confessed = by_telling && h.teller.is_some() && h.teller == h.claim.doer();
    let basis = match h.teller.filter(|t| by_telling && (confessed && *t != q.asker || told_by(q, &mut message, *t))) {
        Some(teller) => Basis::Told(teller),
        None => {
            let mut hash = Hash64::new();
            h.claim.hash_into(&mut hash);
            Basis::Held(hash.finish())
        }
    };
    let own = basis == Basis::Told(q.asker);
    if own {
        untimed(&mut message);
    }
    Found { message, basis, certainty: if own || confessed { Certainty::Sure } else { super::certainty_of(h) } }
}

fn untimed(m: &mut Message) {
    if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
        if matches!(attrs.tense, Some((Tense::Now, _))) {
            attrs.tense = None;
        }
    }
}

/// The beliefs that answer role for role.
fn strict(q: &Query, question: &Message, found: &mut Vec<Cand>, open: bool) {
    let Some((_, _, qattrs)) = event(question) else { return };
    let requested = RequestedDay::of(question, q.tr.heard.unwrap_or(q.now));
    for h in beliefs(q, open) {
        let record = h.claim.message();
        let Some((concept, _, _)) = event(record) else { continue };
        // Role comparison below deliberately omits Time. Check it against the event day here.
        if h.claim.is_deed() && requested.rejection(h.claim.day()).is_some() {
            continue;
        }
        // The reader gives "What did I kill?" the present: what the asker told of a deed of their own answers it all the same.
        let own_told = question.act == MAct::AskWh && h.teller == Some(q.asker) && h.claim.is_deed() && past_held(q, h);
        if !(fits_tense(q, qattrs, h) || own_told && tense(qattrs) == Tense::Now) {
            continue;
        }
        if let Some(cover) = coverage(q, question, record, &|r| r != Role::Time) {
            push_covering(found, HELD, found_of(q, h, concept), cover);
        }
    }
}

/// The value of a role of an event, as the node it points to.
fn role_node<'a>(m: &'a Message, role: Role) -> Option<&'a Node> {
    let (_, roles, _) = event(m)?;
    roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| node(m, *id))
}

/// A yes-or-no question no record agrees with: the record of the same event that differs in the one role the question gave,
/// the agent (when the question gives the patient or theme, and they agree) or the place (when the agent agrees), says what
/// is held instead, as a record and with its certainty; it never says no.
fn instead(q: &Query, question: &Message, found: &mut Vec<Cand>, open: bool) {
    let Some((_, _, qattrs)) = event(question) else { return };
    let requested = RequestedDay::of(question, q.tr.heard.unwrap_or(q.now));
    let object = role_node(question, Role::Patient).or_else(|| role_node(question, Role::Theme)).is_some();
    for (differs, needs_object) in [(Role::Agent, true), (Role::Place, false)] {
        let Some(Node::En(given)) = role_node(question, differs) else { continue };
        let given = who(q, question, given);
        // "Did you steal something?" is not answered by who did: of its own deeds one says yes or no
        if given == Who::Open || (needs_object && !object) || differs == Role::Agent && given == Who::Person(q.me.0) {
            continue;
        }
        let used = |r: Role| r != differs && r != Role::Time;
        for h in beliefs(q, open) {
            // A correction may supply another agent or place, not another day.
            if h.claim.is_deed() && requested.rejection(h.claim.day()).is_some() {
                continue;
            }
            let record = h.claim.message();
            let Some((concept, _, _)) = event(record) else { continue };
            let Some(Node::En(other)) = role_node(record, differs) else { continue };
            let other = who(q, record, other);
            if other != Who::Open && !agrees(q, &given, &other) && fits_tense(q, qattrs, h) && roles_agree(q, question, record, &used) {
                push(found, HELD, found_of(q, h, concept));
            }
        }
    }
}

/// Who or what a present question asks after: the persons and kinds its roles name, but not the two who talk.
fn asked_after(q: &Query, question: &Message) -> Vec<Who> {
    let Some((_, roles, _)) = event(question) else { return Vec::new() };
    roles
        .iter()
        .filter(|(r, _)| about_role(*r))
        .filter_map(|(_, id)| match node(question, *id) {
            Some(Node::En(e)) => Some(who(q, question, e)),
            _ => None,
        })
        .filter(|w| *w != Who::Open && *w != Who::Person(q.me.0) && *w != Who::Person(q.asker.0))
        .collect()
}

/// What is held about the thing asked after, when no record answers role for role: the beliefs that name it as their agent,
/// patient, theme or topic and fill the asked role, the resident's own sight first, then a sight told, then what is a state,
/// then the rest; then by certainty, then by text.
fn about(q: &Query, question: &Message, found: &mut Vec<Cand>, open: bool) {
    let Some((qconcept, _, qattrs)) = event(question) else { return };
    // Only an open question about the subject: a yes-or-no one asks of an event or a quality, which this pass does not know.
    if tense(qattrs) != Tense::Now || question.act != MAct::AskWh {
        return;
    }
    // A question of an event of its own ("Does Fana have family?") needs a record of that event, never a belief of another.
    if !super::semantic::general(qconcept) {
        return;
    }
    let topical = matches!(lingua::mcl::legend::name_of(qconcept), "Know" | "Tell" | "Say" | "Hear");
    let after = asked_after(q, question);
    if after.is_empty() {
        return;
    }
    let asked = asked_role(question);
    // "Who is the richest person?": what is held of persons does not say which of them is the most
    let is_of = |role: Role| event(question).and_then(|(_, roles, _)| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| node(question, *id)));
    if matches!(is_of(Role::Theme), Some(Node::En(Ent::Asked))) && matches!(is_of(Role::Quality), Some(Node::En(Ent::Desc { qualities, .. })) if !qualities.is_empty()) {
        return;
    }
    for h in beliefs(q, open) {
        let record = h.claim.message();
        let Some((concept, rroles, _)) = event(record) else { continue };
        let value = |role: Role| rroles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| node(record, *id));
        let named = rroles.iter().filter(|(r, _)| about_role(*r)).any(|(_, id)| match node(record, *id) {
            Some(Node::En(e)) => after.iter().any(|a| agrees(q, a, &who(q, record, e))),
            _ => false,
        });
        let filled = asked.is_none_or(|r| match value(r) {
            Some(Node::En(e)) => {
                let w = who(q, record, e);
                w != Who::Open && !after.iter().any(|a| agrees(q, a, &w))
            }
            Some(Node::Nu { .. }) => true,
            _ => false,
        });
        if !named || !filled {
            continue;
        }
        let own_sight = h.evidence >= Evidence::Witnessed && h.teller.is_none();
        let told_sight = h.teller.is_some() && !is_state(concept);
        let class: u8 = if own_sight { 0 } else if told_sight { 1 } else if !h.claim.is_deed() { 2 } else { 3 };
        // A dated thing is of the past: it answers a present question only as a sight, or when the question asks what is known.
        let sight = lingua::mcl::legend::name_of(concept) == "See";
        if past_held(q, h) && !(sight || topical) {
            continue;
        }
        let f = found_of(q, h, concept);
        let key = class * 8 + rank(f.certainty);
        push_ranked(found, key, HELD, f, Coverage::whole());
    }
}

/// The message of a fact the visitor told of themself, one row by kind: the event and the role the fact fills. None for a
/// kind that has no sentence of its own.
fn fact_message(f: &Fact) -> Option<Message> {
    let me = Np::Speaker;
    let say = |event: Concept| Say::new(Act::Assert, event);
    let s = match f.said.kind {
        // work told as a clause is that clause
        FactKind::Trade if f.said.concept.is_none() => return crate::player_facts::clause_message(&f.said),
        FactKind::Trade => say(Concept::Do).agent(me).thing(Np::A(f.said.concept?)),
        // where one comes from is the source of the coming, as the reader gives it ("Where am I from?")
        FactKind::Origin if f.said.pred == Some(Concept::Live) => say(Concept::Live).agent(me).place(crate::player_facts::origin_np(&f.said)?),
        FactKind::Origin => return crate::player_facts::coming_from(me, crate::player_facts::origin_np(&f.said)?),
        FactKind::Kin if f.said.text.is_empty() => say(Concept::Have).agent(me).thing(Np::A(f.said.concept?)),
        FactKind::Age => say(Concept::Have).agent(me).thing(Np::Bare(Concept::Year)).qty(f.said.text.parse().ok()?),
        FactKind::State => {
            let plan = crate::player_facts::heard_plan(&f.said, &lingua::say::Arg::Speaker, false)?;
            return crate::line::message(&plan).cloned();
        }
        // The deed told, with what it was done to when the line named it ("I killed a wolf").
        FactKind::Plan => {
            let deed = say(f.said.pred?).agent(me).time(f.said.time.clone());
            // where it was done, when the line or the answer to the resident's own question gave a place
            let deed = if f.said.text.is_empty() { deed } else { deed.place(Np::Name(f.said.text.clone())) };
            match f.said.concept {
                Some(c) => deed.patient(Np::A(c)),
                None => deed,
            }
        }
        // a deed told with any verb is its own clause
        FactKind::Deed => return crate::player_facts::clause_message(&f.said),
        // what was told of theirs or of another toward them is its own clause too
        FactKind::About => return crate::player_facts::clause_message(&f.said),
        _ => return None,
    };
    s.lossless().then(|| s.message())
}

/// What the visitor told of themself and the resident holds, as records: each said as told, by the teller it has.
fn visitor(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    for fact in q.tr.facts {
        let Some(mut message) = fact_message(fact).and_then(|m| crate::memory::bound(&m, q.asker, q.me)) else { continue };
        // What was told of a deed is of the past whatever tense the reader gave the question ("What did I kill?" reads as present).
        let deed = event(&message).is_some_and(|(c, _, _)| !is_state(c));
        // A deed kept with its own tense answers a question of the past only: "Do I sell bread?" is not "I sold bread.".
        let fits = matches(q, question, &message) || fact.said.kind != FactKind::Deed && deed && roles_agree(q, question, &message, &|_| true);
        if !fits || !told_by(q, &mut message, fact.teller) {
            continue;
        }
        // that it was told is sure to the one who told it, and it is said with no "now"
        let certainty = if fact.teller == q.asker { untimed(&mut message); Certainty::Sure } else { certainty_by(fact.percent) };
        push(found, VISITOR, Found { message, basis: Basis::Told(fact.teller), certainty });
    }
}

/// Whether a yes-or-no question leaves a role unsaid ("Are you sure?"): it says too little for a record to agree with it.
pub(super) fn unsaid(question: &Message) -> bool {
    question.act == MAct::AskIf
        && event(question).is_some_and(|(_, roles, _)| roles.iter().any(|(r, id)| *r == Role::Quality && matches!(node(question, *id), Some(Node::En(Ent::Unknown)))))
}

/// The beliefs and the visitor's facts as sources of the query. When no record answers role for role, a yes-or-no question
/// is answered by the record that differs in one role, and an open question by what is held of the thing it asks after.
pub(super) fn held(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    run(q, question, found, false);
}

fn run(q: &Query, question: &Message, found: &mut Vec<Cand>, open: bool) {
    if !unsaid(question) {
        strict(q, question, found, open);
        if !open {
            visitor(q, question, found);
        }
        if !answered(found) && question.act == MAct::AskIf {
            instead(q, question, found, open);
        }
    }
    if !answered(found) {
        about(q, question, found, open);
    }
}

/// Whether the one asked owns up to a wrong of its own: an honest one, to one it trusts.
fn admits(q: &Query) -> bool {
    q.g.sim.world().people.get(q.me.index()).is_some_and(|p| p.character.honesty >= 60)
        && tells(q.g.soc.minds.relation(q.me, q.asker).trust) == Tells::Openly
}

/// "Did you insult Wiric?" answered by one who owns up: the deed as held.
fn admitted(q: &Query, question: &Message, reg: Register) -> Option<Turn> {
    let mine = event(question).is_some_and(|(_, roles, a)| tense(a) == Tense::Past
        && roles.iter().any(|(r, id)| *r == Role::Agent && matches!(node(question, *id), Some(Node::En(Ent::Addressee)))));
    if !q.tr.basis || !mine || !admits(q) {
        return None;
    }
    let mut found = Vec::new();
    strict(q, question, &mut found, true);
    found.sort_by(Cand::order);
    let f = found.into_iter().find(|c| c.cover.is_whole())?.found;
    let plan = super::said_unasked(q, &f, reg)?;
    Some(Turn::of(vec![plan], 0, None, 0).with_basis(f.basis))
}

/// A yes-or-no question of a wrong of one's own that the record did not answer: with none held it is denied (its own
/// deeds it knows), with one held it is not told.
fn own_deed_asked(q: &Query, question: &Message, reg: Register) -> Option<Turn> {
    let (concept, roles, attrs) = event(question)?;
    let mine = roles.iter().any(|(r, id)| *r == Role::Agent && matches!(node(question, *id), Some(Node::En(Ent::Addressee))));
    let done = tense(attrs) == Tense::Past || attrs.aspect == Some(Aspect::Done);
    // Whether the event is a wrong is what the deed table says of one done to someone.
    let mut deed = world::Gist::new(lingua::mcl::legend::name_of(concept));
    deed.patient = world::Who::Someone;
    if !q.tr.basis || question.act != MAct::AskIf || attrs.negative || !mine || !done || !world::About::wrong(&deed) {
        return None;
    }
    let held = crate::answers::hush::held_of(&q.g.soc.minds, q.me)
        .any(|h| overmind::own_wrong(q.me, &h.claim) && event(h.claim.message()).is_some_and(|(k, _, _)| k == concept));
    let plan = if held {
        Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said()
    } else {
        Say::bare(Act::Refuse).register(reg).said()
    };
    Some(Turn::of(vec![plan], 0, None, 0).with_basis(Basis::SelfModel))
}

/// Whether something is held that answers the question whole or in part, told to this asker or not.
pub(super) fn kept_back(q: &Query, question: &Message) -> bool {
    let mut found = Vec::new();
    strict(q, question, &mut found, true);
    !found.is_empty()
}

/// The refusal that says a belief answers the question but the resident does not tell it to this asker (never "I don't know.").
pub(super) fn refusal(q: &Query, question: &Message) -> Option<Turn> {
    // the doer of a deed nothing names is only not known: nothing of it is kept back
    if super::doer_of_nothing(question) {
        return None;
    }
    let mut found = Vec::new();
    let done = event(question).is_some_and(|(c, _, a)| tense(a) == Tense::Past && !is_state(c));
    let state = !done && super::family_of(question) == Some(Family::People) && event(question).is_some_and(|(_, _, a)| tense(a) == Tense::Now);
    if !q.tr.basis || !(done || state) || (asked_role(question).is_none() && question.act != MAct::AskIf) {
        return None;
    }
    if state {
        strict(q, question, &mut found, true);
    } else {
        run(q, question, &mut found, true);
    }
    if let (true, Some(out), Some(why)) = (answered(&found), q.tr.beside, crate::answers::own::refusal_reason(q.me, q.asker, q.g, true)) {
        out.borrow_mut().get_or_insert_with(Default::default).why = Some(why);
    }
    let plan = Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said();
    answered(&found).then(|| Turn::of(vec![plan], 0, None, 0).with_basis(Basis::Formula))
}

/// A state held of others: a present record of the event asked, in which neither of the two who talk takes part.
fn third_state(me: u32, asker: u32, asked: Option<MConcept>, f: &Found) -> bool {
    matches!(f.basis, Basis::Held(_) | Basis::Told(_)) && event(&f.message).is_some_and(|(c, roles, a)| tense(a) == Tense::Now
        && asked.is_some_and(|k| super::semantic::event_agrees(k, c))
        && !roles.iter().any(|(_, id)| matches!(node(&f.message, *id), Some(Node::En(Ent::Person(p))) if *p == me || *p == asker)))
}

/// What may answer: a question of what was done answers from every source; a present question word only from the self model and the town model,
/// the town, the board, what the asker told and a state held of others: the arms of the present state (the stock, the
/// ladder) say what the world is now, and a record of a past day is not that. A yes-or-no question about the one
/// asked is answered early from the self model only, and at the last resort from every source.
pub(super) fn keeps(q: &Query, question: &Message, early: bool) -> impl Fn(&Found) -> bool {
    let past = event(question).is_some_and(|(_, _, a)| tense(a) == Tense::Past);
    let (asker, yes_no) = (q.asker, question.act == MAct::AskIf);
    let (me, asked) = (q.me.0, event(question).map(|(c, _, _)| c));
    move |f| match (past, yes_no) {
        (true, _) => true,
        (false, true) => !early || matches!(f.basis, Basis::SelfModel | Basis::World("town")) || third_state(me, asker.0, asked, f),
        (false, false) => third_state(me, asker.0, asked, f)
            || (!matches!(f.basis, Basis::Held(_) | Basis::Mem(_)) && !matches!(f.basis, Basis::Told(t) if t != asker)),
    }
}

/// The best answer as a turn resting on what it was found in, or none: then today's answer stands. A belief of a deed that
/// answers but is kept back from the asker is refused, never "I don't know."; only this call, the last resort, says it.
pub(crate) fn answer(q: &Query, question: &Message, reg: Register) -> Option<Turn> {
    let question = &ever(question);
    answer_from(q, question, reg, keeps(q, question, false))
        .or_else(|| if ask(q, question).is_empty() { admitted(q, question, reg).or_else(|| refusal(q, question)).or_else(|| own_deed_asked(q, question, reg)) } else { None })
}

/// The early call, before the older arms: the same without the refusal and, for a yes-or-no question, from the self model only.
pub(crate) fn answer_early(q: &Query, question: &Message, reg: Register) -> Option<Turn> {
    if own_told(q, question) {
        return None;
    }
    let question = &ever(question);
    answer_from(q, question, reg, keeps(q, question, true)).or_else(|| {
        // a state held of another and not told this asker is refused here too: no later arm may say "I don't know."
        let now = event(question).is_some_and(|(_, _, a)| tense(a) == Tense::Now);
        (now && super::family_of(question) == Some(Family::People) && ask(q, question).is_empty()).then(|| refusal(q, question)).flatten()
    })
}

/// "Have you ever stolen anything?": whether a deed was ever done asks of the past.
pub(crate) fn ever(question: &Message) -> Message {
    let mut asked = question.clone();
    if let Some(Node::Ev { concept, attrs, .. }) = asked.nodes.first_mut() {
        if attrs.aspect == Some(Aspect::Done) && tense(attrs) == Tense::Now && !is_state(*concept) {
            attrs.tense = Some((Tense::Past, None));
            attrs.aspect = None;
        }
    }
    asked
}

/// "Where am I from?", "What do I do?" from one who told it: what they told last answers, in the older arm
/// (`reply/respond/facts.rs`). The records hold every telling, the ones it replaced too.
fn own_told(q: &Query, question: &Message) -> bool {
    let Some((concept, roles, attrs)) = event(question) else { return false };
    // "What did I do yesterday?" asks of deeds, not of the work told
    if tense(attrs) == Tense::Past {
        return false;
    }
    let kind = match lingua::mcl::legend::name_of(concept) {
        "Come" | "Live" => FactKind::Origin,
        "Do" => FactKind::Trade,
        _ => return false,
    };
    question.act == MAct::AskWh
        && roles.iter().any(|(r, id)| *r == Role::Agent && matches!(node(question, *id), Some(Node::En(Ent::Speaker))))
        && q.tr.facts.iter().any(|f| f.said.kind == kind || (kind == FactKind::Origin && crate::player_facts::of_origin(f)))
}

#[cfg(test)]
mod tests;
