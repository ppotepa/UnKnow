//! Looking a thing up in the memory and wording what was found.

use super::*;

pub(super) fn profile_of(a: &Ask) -> Profile {
    a.g.sim.world().people.get(a.me.index()).map_or_else(Profile::plain, Profile::of)
}

pub(super) fn attributed(a: &Ask, m: &memory::Mem) -> bool {
    m.kind == memory::Kind::Move && m.ev == memory::Ev::Heard
        && m.msg.speaker == Ent::Person(a.asker.0) && m.msg.addressee == Ent::Person(a.me.0)
}

pub(super) fn cue_event(cue: &Cue, route: &'static str) -> crate::trace::RecallEvent {
    crate::trace::RecallEvent::Cue { route, verb: cue.verb, source: cue.ev,
        other: cue.other.map(|p| p.0), preferred: cue.preferred.is_some(), days: cue.days,
        minutes: cue.minutes, mentions: cue.mentions.len(), places: cue.places.len() }
}

pub(super) fn candidate(a: &Ask, m: &memory::Mem, score: Option<memory::RecallScore>) -> crate::trace::RecallEvent {
    use crate::trace::RecallEvent::*;
    if !attributed(a, m) { return Reason("speaker-mismatch-admitted") }
    Candidate { fp: m.fp, day: m.day, first: m.first, last: m.last, source: m.ev,
        speaker: a.asker.0, learned: None, score }
}

fn weighted(a: &Ask, w: &Want, trace: crate::trace::Cell<'_>) -> memory::Recalled {
    use crate::trace::{observe_recall as record, RecallEvent::*};
    let cue = cue_of(a, w);
    let time = when_of(a.now);
    let profile = profile_of(a);
    if trace.is_none() || w.shape != Shape::Line {
        return a.memory.recall(a.me, &cue, time, &profile);
    }
    record(trace, || cue_event(&cue, "weighted"));
    let mut visited = false;
    let result = a.memory.recall_observed(a.me, &cue, time, &profile, |m, score| {
        visited = true;
        record(trace, || match score {
            Err(why) => Reason(why),
            Ok(score) => candidate(a, m, Some(score)),
        });
    });
    record(trace, || match result.mem.as_ref() {
        Some(m) if attributed(a, m) => Ranked { fp: m.fp, confidence: result.confidence, found: result.found, miss: result.miss },
        Some(_) => Reason("ranked-speaker-mismatch"),
        None if !visited => Reason("empty-holder"),
        None => Reason("no-admissible"),
    });
    if result.mem.is_some() && result.miss == 0 && result.confidence < 10 {
        record(trace, || Reason("weighted-low-confidence"));
    }
    result
}

pub(super) fn recall(a: &Ask, w: &Want, trace: crate::trace::Cell<'_>) -> Found {
    // "Do you remember me?" is the last talk before any sight.
    if let Shape::Remember(who) = w.shape {
        if who == a.asker {
            let mut cue = cue_of(a, w);
            cue.kinds = vec![memory::Kind::Talk, memory::Kind::Trade];
            let r = a.memory.recall(a.me, &cue, when_of(a.now), &profile_of(a));
            if r.mem.is_some() && r.miss == 0 {
                return Found { word: memory::recall_word(r.confidence, r.found), mem: r.mem };
            }
        }
    }
    let r = weighted(a, w, trace);
    // A record that misses what was asked (the thing, the place, the part of the day) is not the one asked about.
    let mut word = match (&r.mem, r.miss) {
        (Some(_), 0) => memory::recall_word(r.confidence, r.found),
        _ => Recall::Nothing,
    };
    if let Some(rec) = &r.mem {
        // A gift is not a payment. Explicit counts have already constrained the search.
        let free = w.shape == Shape::Trade && w.event == "Pay" && memory::amounts(&rec.msg).1 == 0;
        if free {
            word = Recall::Nothing;
        }
    }
    if w.first {
        // Of the records the question admits, the oldest.
        if let Some(rec) = a.memory.matching(a.me, &cue_of(a, w)).pop() {
            let word = memory::recall_word(rec.clarity, 1);
            return Found { word, mem: Some(rec.clone()) };
        }
    }
    if word == Recall::Nothing {
        // Of what one would know, no record is a no.
        return Found { word: Recall::No, mem: None };
    }
    Found { word, mem: r.mem }
}

/// What the composer says of a plan, when it says it whole.
pub(super) fn worded(plan: &SpeechPlan) -> Option<String> {
    // The composer is the speaker (the switch is read once; asking sets it).
    let _ = crate::answer::old_composer();
    let r = crate::speech::default_tongue().realize(plan, &LanguageContext::everything());
    (r.lost.is_empty() && !r.text.trim().is_empty()).then_some(r.text)
}

/// The line the composer says of a message a record holds, from the point of view of the one asked ("I sold you
/// two loaves for 4 coins."); none when it cannot be said whole.
/// A day word of the record ("today") is meant for the day of the record: said on a later day it moves with the day
/// (`day::set_time`), and a record whose day has no word is not said with a wrong one (P29c, told days).
pub(super) fn told_later(a: &Ask, m: &mut Message, day: u32) -> Option<()> {
    if u64::from(day) >= a.now.day() {
        return Some(());
    }
    let time = match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(r, _)| *r == Role::Time).and_then(|(_, id)| m.nodes.get(usize::from(id.0))),
        _ => None,
    };
    let Some(Node::En(Ent::Desc { concept, .. })) = time else { return Some(()) };
    let day = u64::from(day);
    let named = match legend::name_of(*concept) {
        "Today" => day,
        "Yesterday" => day.checked_sub(1)?,
        "Tomorrow" => day.checked_add(1)?,
        _ => return Some(()),
    };
    let label = super::super::when::day_word(named, a.now)?;
    super::super::day::set_time(m, &label)
}

/// A promise of the asker's, said back as their word and not as a deed: "You said that you would bring me the hide."
pub(super) fn promised_back(a: &Ask, rec: &memory::Mem) -> Option<SpeechPlan> {
    let mut m = rec.msg.clone();
    if matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative) {
        return None;
    }
    for n in &mut m.nodes {
        if let Node::En(e) = n {
            if *e == Ent::Addressee {
                *e = Ent::Person(a.me.0);
            }
        }
    }
    let say = crate::turns::deed_say(&m, a.me, lingua::acts::Act::Assert)?
        .verb_group(Some(lingua::mcl::Tense::Future), None, lingua::mcl::Modality::None)
        .said_by(lingua::say::Np::Addressee);
    Some(say.plan())
}

/// A line the asker said, said back: "You told me that your brother lives in the capital."
pub(super) fn told_back(a: &Ask, rec: &memory::Mem) -> Option<SpeechPlan> {
    let mut m = rec.msg.clone();
    if m.act != MAct::Assert {
        return None;
    }
    told_later(a, &mut m, rec.day)?;
    for n in &mut m.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                Ent::Person(p) if *p == a.asker.0 => *e = Ent::Addressee,
                Ent::Person(p) if *p == a.me.0 => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    m.act = MAct::Assert;
    m.certainty = lingua::mcl::Certainty::Sure;
    m.speaker = Ent::Speaker;
    m.addressee = Ent::Addressee;
    m.source = lingua::mcl::Source::Told(Ent::Addressee);
    let m = m.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, Register::Plain)
}

pub(super) fn remembered_event(a: &Ask, msg: &Message, day: u32) -> Option<SpeechPlan> {
    let mut m = msg.clone();
    told_later(a, &mut m, day)?;
    for n in &mut m.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Person(p) if *p == a.me.0 => *e = Ent::Speaker,
                Ent::Person(p) if *p == a.asker.0 => *e = Ent::Addressee,
                _ => {}
            }
        }
    }
    m.act = MAct::Assert;
    m.certainty = lingua::mcl::Certainty::Sure;
    m.speaker = Ent::Speaker;
    m.addressee = Ent::Addressee;
    m.source = lingua::mcl::Source::None;
    crate::speech::default_tongue().plan_of(&m, Register::Plain)
}

/// A sale seen from the buyer: `Buy(agent: buyer, theme, amount)`, with no word of the seller ("You bought one loaf
/// for 2 coins.").
pub(super) fn as_purchase(sale: &Message) -> Option<Message> {
    let mut m = sale.clone();
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first_mut() else { return None };
    *concept = legend::concept("Buy")?;
    roles.retain(|(r, _)| *r != Role::Agent && *r != Role::Source);
    for (r, _) in roles.iter_mut() {
        if *r == Role::Recipient {
            *r = Role::Agent;
        }
    }
    roles.sort_by_key(|(r, _)| *r as usize);
    Some(m.canonical())
}

/// "2 coins", "1 coin".
pub(super) fn coins_said(n: u32) -> String {
    if n == 1 { "1 coin".to_string() } else { format!("{n} coins") }
}

/// "You paid me 2 coins." / "I paid you 2 coins.", from the composer when it says it whole.
pub(super) fn payment_plan(asker_paid: bool, coins: u32) -> SpeechPlan {
    use lingua::say::Np;
    let (agent, patient) = if asker_paid { (Np::Addressee, Np::Speaker) } else { (Np::Speaker, Np::Addressee) };
    let say = Say::new(Act::Assert, lingua::concepts::Concept::Pay).agent(agent).patient(patient).coins(coins).verb_group(
        Some(lingua::mcl::Tense::Past),
        None,
        lingua::mcl::Modality::None,
    );
    say.plan()
}

/// "How much?": the coins, as sure as the memory is.
pub(super) fn how_much(word: Recall, coins: u32) -> String {
    match word {
        Recall::Sure => format!("{}.", coins_said(coins)),
        Recall::Think => format!("I think it was {}.", coins_said(coins)),
        Recall::Unsure => "I'm not sure how much.".to_string(),
        Recall::No | Recall::Nothing => "I don't remember.".to_string(),
    }
}

/// "You asked me about apples." from the topic of a remembered line: its theme or topic, through the composer (the
/// plural of a thing is its own).
pub fn repeat_question(rec: &memory::Mem, certainty: Certainty) -> Option<String> {
    let words = if asked_about_addressee_age(&rec.msg) {
        "You asked me how old I am.".to_string()
    } else {
        match topic_plan(rec, "Ask") {
            Some(plan) => worded(&plan)?,
            None => question_said(&rec.msg)?,
        }
    };
    Some(if certainty == Certainty::Think { format!("I think {}", lower(&words)) } else { words })
}

/// "You asked me what I do." from a remembered question that names no thing or topic: the question word of the role
/// that was asked ("what", "where", "when") and the clause of the one it was about, seen from the answerer ("you" of
/// the line is "I" here). Only a question with the one asked role and the agent, a person it can say, is said; any
/// other is left to the caller.
pub(super) fn question_said(m: &Message) -> Option<String> {
    use lingua::say::Np;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskWh || attrs.negative {
        return None;
    }
    let mut asked = None;
    let mut agent = None;
    for (role, id) in roles {
        match (role, node(m, *id)) {
            (_, Some(Node::En(Ent::Asked))) if asked.is_none() => asked = Some(*role),
            (Role::Agent, Some(Node::En(Ent::Addressee))) => agent = Some(Np::Speaker),
            (Role::Agent, Some(Node::En(Ent::Speaker))) => agent = Some(Np::Addressee),
            _ => return None,
        }
    }
    let word = match asked? {
        Role::Theme | Role::Patient | Role::Topic => "what",
        Role::Place | Role::Goal => "where",
        Role::Time => "when",
        _ => return None,
    };
    let verb = lingua::concepts::from_mcl(*concept)?;
    let tense = attrs.tense.map(|(t, _)| t);
    let clause = Say::new(Act::Assert, verb).agent(agent?).verb_group(tense, None, lingua::mcl::Modality::None);
    let said = worded(&clause.plan())?;
    // The composer fills the empty places of the clause ("I do something now."): the question asked after them.
    let mut clause = said.trim().trim_end_matches('.');
    while let Some(rest) = ["something", "now"].iter().find_map(|w| clause.strip_suffix(w).map(str::trim_end)) {
        clause = rest;
    }
    // The clause must stand alone: no object of its own was said.
    (!clause.is_empty() && clause.split(' ').count() <= 3).then(|| format!("You asked me {word} {}.", clause.replacen("You ", "you ", 1)))
}

pub(super) fn topic_plan(rec: &memory::Mem, event: &str) -> Option<SpeechPlan> {
    use lingua::say::Np;
    let m = &rec.msg;
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let concept = [Role::Theme, Role::Topic].into_iter().find_map(|r| {
        let (_, id) = roles.iter().find(|(x, _)| *x == r)?;
        match node(m, *id) {
            Some(Node::En(Ent::Desc { concept, of: None, .. })) => Some(*concept),
            _ => None,
        }
    })?;
    let thing = lingua::concepts::from_mcl(concept)?;
    let verb = lingua::concepts::from_mcl(legend::concept(event)?)?;
    let topic = if legend::entry(concept).class == legend::Class::Place { Np::The(thing) } else { Np::Bare(thing) };
    let say = Say::new(Act::Assert, verb)
        .agent(lingua::say::Np::Addressee)
        .patient(Np::Speaker)
        .thing(topic)
        .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None);
    Some(say.plan())
}

/// A place as it stands in a sentence: "the well", "Market Square".
pub(super) fn place_said(a: &Ask, l: u32) -> Option<String> {
    a.g.sim.world().places.get(PlaceId(l).index()).map(|p| place_sentence(&p.name, p.kind))
}

/// The name of a place as it stands in a sentence: the well is "the well", another name with a leading "The" has it
/// small ("the Ember Plow"), and any other is as it is ("Market Square").
pub(super) fn place_sentence(name: &str, kind: PlaceKind) -> String {
    match name.strip_prefix("The ") {
        Some(_) if kind == PlaceKind::Well => "the well".to_string(),
        Some(rest) => format!("the {rest}"),
        None => name.to_string(),
    }
}
