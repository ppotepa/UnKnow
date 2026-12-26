//! Pronouns and picked things, against the records of the talk.

use super::*;

/// The fragment "The red one." answering the listener's "Which one?" (`Act::Clarify` over an asked thing, the `Dialogue::WhichItem`
/// of the town): a typed filler of that one pending slot, `Be` of the thing with the quality said (the shape `roles_missing` lets
/// an answer of "which one" have). It binds only while the question is the last line and a pair is at hand, that is, at least two
/// things were spoken of; with none the question is stale and the line is read as it stands. The things are of one concept (the
/// pair differs by an attribute): when the mentions carry a quality (`Mention::quality`) the filler names the one thing that has
/// it, with its referent, provided every other thing is known to differ; two with the quality are a tie (`ambiguous_ref`,
/// confidence 60: the repair asks again). When they carry none the filler names the concept with no referent, so the town
/// matches the quality against its own pair or asks again. Things of different concepts leave the filler disputed
/// (`ambiguous_ref`, confidence 60, the newest concept), as `compare` does for a tie. A line that says more than the fragment
/// ("I want the red one.", "The red one is cheap.", "The red one?") is no filler: a new statement or question supersedes it.
pub(super) fn resolve_which_one(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let asked = cx.last.as_ref().filter(|u| u.act == Act::Clarify)?.content.as_ref()?;
    (asked.pred == Concept::Be && asked.thing == Arg::Asked && asked.agent == Arg::None).then_some(())?;
    let trimmed = text.trim().trim_end_matches(['.', '!']);
    if !trimmed.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || c == '\'') {
        return None;
    }
    let w = lower_words(trimmed);
    let body: &[String] = match w.as_slice() {
        [article, rest @ ..] if matches!(article.as_str(), "the" | "that" | "this") => rest,
        all => all,
    };
    let [quality, one] = body else { return None };
    if one != "one" {
        return None;
    }
    let quality = super::super::lexicon::quality_word(quality)?;
    let set = things(cx);
    if set.len() < 2 {
        return None;
    }
    // what the mentions say of themselves (`Mention::quality`): one thing told by the quality, all the others known to differ,
    // is the pick; two or more with it are a tie; none known leaves the town to match the quality against its own pair
    let named: Vec<&&Mention> = set.iter().filter(|m| m.quality == Some(quality)).collect();
    let others_differ = set.iter().all(|m| m.quality.is_some());
    let (concept, referent, disputed, confidence) = match named.as_slice() {
        [one] if others_differ => (one.concept, one.id, false, 85),
        [_, _, ..] => (named[named.len() - 1].concept, None, true, 60),
        _ => {
            let newest = set.last()?.concept;
            let mixed = set.iter().any(|m| m.concept != newest);
            (newest, None, mixed, if mixed { 60 } else { 80 })
        }
    };
    let mut c = Content::new(Concept::Be);
    c.thing = Arg::Thing { concept, det: Det::The, referent };
    c.quality = Some(quality);
    let mut a = reading(Act::Assert, Some(c), confidence);
    a.ambiguous_ref = disputed;
    Some(a)
}

pub(super) fn resolve_or_choice(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let trimmed = text.trim();
    if !trimmed.ends_with('?') || trimmed.contains(',') || trimmed.contains(';') {
        return None;
    }
    let inner = &trimmed[..trimmed.len() - 1];
    if inner.contains('?') || inner.contains('.') || inner.contains('!') {
        return None;
    }
    let ow = orig_words(text);
    let lw: Vec<String> = ow.iter().map(|s| s.to_lowercase()).collect();
    let or_pos = lw.iter().rposition(|w| w == "or")?;
    let np2_words = &ow[or_pos + 1..];
    if np2_words.is_empty() || np2_words.len() > 2 || or_pos < 3 {
        return None;
    }
    let det_before = or_pos >= 2
        && matches!(
            lw[or_pos - 2].as_str(),
            "the" | "a" | "an" | "some" | "any" | "this" | "that" | "my" | "your"
        );
    let np1_start = if det_before && or_pos >= 4 { or_pos - 2 } else { or_pos - 1 };
    if np1_start < 2 {
        return None;
    }
    let np1_words = &ow[np1_start..or_pos];
    let arg1 = qud_noun_arg(np1_words, cx)?;
    let arg2 = qud_noun_arg(np2_words, cx)?;
    if arg1 == arg2 || kind_of_arg(&arg1) != kind_of_arg(&arg2) {
        return None;
    }
    let prefix = ow[..np1_start].join(" ");
    let q1 = format!("{prefix} {}?", np1_words.join(" "));
    let q2 = format!("{prefix} {}?", np2_words.join(" "));
    let a1 = super::read::analyze_plain(&q1, cx);
    let a2 = super::read::analyze_plain(&q2, cx);
    let clean = |a: &Analysis| !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none();
    if !clean(&a1) || !clean(&a2) {
        return None;
    }
    let mut r1 = a1.readings[0].clone();
    let r2 = a2.readings[0].clone();
    if matches!(r1.utt.act, Act::AskWh(_)) || matches!(r2.utt.act, Act::AskWh(_)) {
        return None;
    }
    let mut c2 = r2.utt.content.clone()?;
    c2.frame = None;
    c2.link = None;
    let c1 = r1.utt.content.as_mut()?;
    c1.frame = None;
    c1.link = Some(Box::new(Link { op: crate::mcl::Op::Or, others: vec![c2], holder: Arg::None }));
    let seq = super::sequence::Sequence {
        messages: vec![super::sequence::Message {
            span: (0, text.len()),
            reading: Some(r1.clone()),
            unknown: Vec::new(),
            unsupported: false,
        }],
        choices: Vec::new(),
    };
    Some(Analysis {
        class_only: Vec::new(),
        readings: vec![r1.clone(), r2.clone()],
        unknown: Vec::new(),
        missing: Vec::new(),
        unsupported: None,
        ambiguous_ref: false,
        sentences: vec![r1],
        alternatives: vec![r2],
        seq,
        marks: Vec::new(),
    })
}

/// Whether the "it" of a clause is nobody's: it is said to be a time or the weather ("Is it going to be a dry week?"), a deed takes
/// so long ("How long does it take on foot?"), or what is so of it is a deed said after it ("Is it safe to go there?"). Such an "it"
/// means nothing of the talk, however near a thing was named.
pub(in crate::english) fn impersonal(c: &Content) -> bool {
    use crate::mcl::{legend, Ent, Node, Role};
    let Some(m) = c.frame.as_ref().and_then(|f| f.message.as_deref()) else { return false };
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return false };
    let is = legend::name_of(*concept) == "Be";
    let node = |id: &crate::mcl::NodeId| m.nodes.get(usize::from(id.0));
    let open = roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Theme) && matches!(node(id), Some(Node::En(Ent::Unknown))));
    // "Is it going to be hot tomorrow?": at some time it is what a day is like
    let timed = is && roles.iter().any(|(r, _)| *r == Role::Time);
    open && roles.iter().any(|(role, id)| match node(id) {
        Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) => {
            let name = legend::name_of(*concept);
            name == "Duration" || is && *role == Role::Quality && (crate::concepts::from_mcl(*concept).is_some_and(super::is_time_concept) || matches!(name, "Weather" | "Rain") || timed && crate::english::graph::SKY.contains(&name))
        }
        Some(Node::Ev { .. } | Node::Op { .. }) => is || legend::name_of(*concept) == "Feel",
        _ => false,
    })
}

/// The reading of a follow-up the parser would misread or not read, against the records: None when
/// the line is none of those. [`super::read::analyze`] asks first.
pub fn resolve(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let w = lower_words(text);
    let key = w.join(" ");
    match key.as_str() {
        // "And you?": the last question asked of the speaker, turned to the listener
        "and you" | "what about you" | "how about you" | "and yourself" => {
            let (act, c) = last_question(cx)?;
            return Some(reading(act, Some(turned(&c)), 85));
        }
        // "Why not?": the reason of the last refusal
        "why not" | "but why not" | "and why not" => {
            return Some(match last_refusal(cx) {
                Some(Utterance { content: Some(c), .. }) => super::super::moves::why_said(c),
                Some(_) => reading(Act::AskWh(Wh::Why), None, 85),
                // nothing was refused: the bare "Why?" of the parser, which asks about the last claim
                None => super::read::base("Why?", cx),
            });
        }
        "how much are they"
        | "how much are those"
        | "how much are these"
        | "and how much are they"
        | "and how much are those"
            if !cx.mentions.is_empty() =>
        {
            let (m, amb) = match pick_kind(cx, |m| m.kind == Kind::Thing && m.plural) {
                (Some(m), amb) => (Some(m), amb),
                (None, _) => pick_kind(cx, |m| m.kind == Kind::Thing),
            };
            if let Some(m) = m {
                return Some(price_followup(&m, amb, cx));
            }
        }
        "how much is that"
        | "how much is this"
        | "and how much is that"
        | "and how much is this"
            if !cx.mentions.is_empty() =>
        {
            let (m, amb) = match pick_kind(cx, |m| m.kind == Kind::Thing && !m.plural) {
                (Some(m), amb) => (Some(m), amb),
                (None, _) => pick_kind(cx, |m| m.kind == Kind::Thing),
            };
            if let Some(m) = m {
                return Some(price_followup(&m, amb, cx));
            }
        }
        _ => {}
    }
    // "Why?", "How come?": the reason of what was told last
    if let Some(a) = (w.len() <= 2).then(|| bare_why(text, cx)).flatten() {
        return Some(a);
    }
    if let Some((from, to, pick)) = comparison(&w) {
        return Some(compare(&w, from, to, pick, cx));
    }
    if let Some(a) = resolve_which_one(text, cx) {
        return Some(a);
    }
    if let Some(a) = super::fragment::resolve_fragment(text, cx) {
        return Some(a);
    }
    if let Some(a) = super::nominal::resolve_nominal(text, cx) {
        return Some(a);
    }
    if let Some(a) = resolve_or_choice(text, cx) {
        return Some(a);
    }
    None
}

/// A line with "the cheaper one": the phrase is replaced by "it", read with the thing it picks as
/// the only one spoken of; with no pick, "it" stays unresolved, and with a tie the line is marked
/// ambiguous.
pub(super) fn compare(w: &[String], from: usize, to: usize, pick: Pick, cx: &LanguageContext) -> Analysis {
    let set = things(cx);
    let indefinite = matches!(w[from].as_str(), "a" | "an");
    let chosen = choose(&set, pick);
    // "is there a cheaper one" / "have you got a cheaper one": the same question in a shape the parser reads
    let (head, tail): (Vec<String>, &[String]) = if indefinite && w[..from].ends_with(&["is".to_string(), "there".to_string()]) {
        let lead = w[..from].len();
        (w[..lead - 2].iter().cloned().chain(["do", "you", "have"].map(String::from)).collect(), &w[to..])
    } else {
        (w[..from].to_vec(), &w[to..])
    };
    // the indefinite asks whether another of the thing in hand exists: with no pick to compare, the newest thing
    let chosen = if indefinite && matches!(chosen, Ok(None)) { set.last().map(|m| Ok(Some((*m).clone()))).unwrap_or(Ok(None)) } else { chosen };
    let mut words: Vec<String> = head;
    words.push("it".into());
    words.extend(tail.iter().cloned());
    let line = words.join(" ");
    let mut c2 = cx.clone();
    c2.last = None;
    c2.referents.clear();
    c2.mentions.clear();
    let mut ambiguous = false;
    match &chosen {
        Ok(Some(m)) => {
            if let Some(id) = m.id {
                c2.referents.push(Referent { id, concept: m.concept, person: false, name: None });
            } else {
                // a thing named but without an id: the line is read of its concept
                c2.mentions.push(m.clone());
            }
        }
        Ok(None) => {}
        Err(()) => ambiguous = true,
    }
    let mut a = super::read::base(&line, &c2);
    if ambiguous {
        a.ambiguous_ref = true;
        // two fit: the newest is taken, with less confidence, and the repair asks which
        if let Some(m) = set.last() {
            let arg = thing_arg(m);
            for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
                replace_third(&mut r.utt, 2, &arg);
                r.confidence = r.confidence.min(60);
            }
        }
    }
    fill(&mut a, &c2);
    a
}

pub(super) fn each_arg(c: &mut Content, f: &mut dyn FnMut(&mut Arg)) {
    for a in [&mut c.agent, &mut c.patient, &mut c.thing, &mut c.owner, &mut c.place] {
        f(a);
    }
}

/// Whether a concept is a beast of the legend.
fn is_beast(c: Concept) -> bool {
    matches!(crate::mcl::legend::get(c.mcl()).map(|e| e.class), Some(crate::mcl::legend::Class::Animal))
}

/// Whether the message of a line puts its quality at a place ("here"): then "it" is the surroundings.
fn said_of_a_place(m: &crate::mcl::Message) -> bool {
    matches!(m.nodes.first(), Some(crate::mcl::Node::Ev { roles, .. }) if roles.iter().any(|r| r.0 == crate::mcl::Role::Place))
}

/// Whether an utterance holds a pronoun that only the mention list of the listener can resolve ("it", "he", "she", "they"
/// that is not the expletive "it"). A child clause with one is read in the listener's context, not alone.
pub fn needs_mentions(u: &Utterance) -> bool {
    let Some(content) = &u.content else { return false };
    let expletive = super::read::expletive_it(u.act, content);
    let mut c = content.clone();
    let mut open = false;
    let mut look = |a: &mut Arg| {
        if matches!(a, Arg::Unknown | Arg::Third(0..=3)) && !(expletive && *a == Arg::Third(2)) {
            open = true;
        }
    };
    each_arg(&mut c, &mut look);
    for other in c.link.iter_mut().flat_map(|l| l.others.iter_mut()) {
        // only a pronoun of a joined clause is open: what it leaves unsaid is no pronoun
        each_arg(other, &mut |a| {
            if matches!(a, Arg::Third(0..=3)) {
                look(a);
            }
        });
    }
    open || content.link.iter().flat_map(|l| l.others.iter()).any(unnamed_killed)
}

/// "... if I kill it": the "it" of a killing that reads as something not named.
fn unnamed_killed(c: &Content) -> bool {
    c.pred == Concept::Kill && c.patient == Arg::None && c.thing == Arg::Unknown
}

pub(in super::super) fn replace_third(u: &mut Utterance, n: u8, with: &Arg) {
    if let Some(c) = &mut u.content {
        each_arg(c, &mut |a| {
            if *a == Arg::Third(n) {
                *a = with.clone();
            }
        });
    }
}

/// Whether the clause says of its subject what is said of a place: how far it is, or whether it is open.
pub(in super::super) fn wants_place(c: &Content) -> bool {
    c.pred == Concept::Open
        || c.pred == Concept::Be
            && (matches!(c.quality, Some(Quality::Far | Quality::Near | Quality::Shut)) || matches!(c.agent, Arg::Thing { concept: Concept::Distance, .. }))
}

/// Whether the clause says of a thing what is said of work: that one likes it, or that it is hard.
fn wants_work(c: &Content) -> bool {
    c.pred == Concept::Like || c.pred == Concept::Be && c.quality == Some(Quality::Hard)
}

/// Whether a claim tells news: its event is a happening, not a state of the one who has it, and it is told of the past.
/// The tense and aspect are read from the clause, else from the message it carries.
fn told_as_news(c: &Content) -> bool {
    use crate::mcl::{implied, Aspect, Node, Tense};
    let attrs = c.frame.as_ref().and_then(|f| f.message.as_deref()).and_then(|m| match m.nodes.first() {
        Some(Node::Ev { attrs, .. }) => Some(*attrs),
        _ => None,
    });
    let past = c.frame.as_ref().is_some_and(|f| f.tense == Some(Tense::Past))
        || attrs.is_some_and(|a| a.tense.is_some_and(|(t, _)| t == Tense::Past));
    past && !implied::is_state(c.pred.mcl()) && attrs.is_none_or(|a| a.aspect != Some(Aspect::State))
}

/// How many lines back a person is still the one "he" or "she" means.
const PERSON_REACH: u8 = 2;

/// Resolves what the parser left as a pronoun or a bare price question, from the records: "it" is
/// the newest thing (or place, for distance, or when the talk came to the place after the thing), the
/// work of the trade told last ("I am a keeper." "Do you like it?"), "he" and "she" the newest person,
/// "they" the newest plural thing, and "How much?" asks the price of the newest thing. A pronoun with
/// no record stays, and so does the "that" of a remark two things fit ("That is great."), which is about
/// what was said. Never replaces what the parser resolved.
pub fn fill(a: &mut Analysis, cx: &LanguageContext) {
    if cx.mentions.is_empty() {
        return;
    }
    let (thing, thing_amb) = pick_kind(cx, |m| m.kind == Kind::Thing && pointable(m.concept));
    let (place, place_amb) = pick_kind(cx, |m| m.kind == Kind::Place);
    // the settlement everybody stands in is no "it" unless a place is what is asked about
    let (nearby, nearby_amb) = pick_kind(cx, |m| m.kind == Kind::Place && m.concept != Concept::Town);
    let (lodging, _) = pick_kind(cx, |m| m.concept == Concept::Room);
    // the two who talk are never "he" or "she"
    let talks = |n: &str| [&cx.speaker_name, &cx.addressee_name].into_iter().flatten()
        .any(|t| t.eq_ignore_ascii_case(n) || t.split_whitespace().next().is_some_and(|first| first.eq_ignore_ascii_case(n)));
    // "Alta is married.": the one named is spoken of, the husband only said to be there; a trade said beside a name is that
    // person's, never another's
    let named = cx.mentions.iter().filter(|m| m.kind == Kind::Person && m.name.is_some()).map(|m| m.ago).min();
    let a_person = |m: &Mention| m.kind == Kind::Person
        // one who was named stays the one meant; one only told by a trade or a tie fades
        && (m.name.is_some() || m.ago <= PERSON_REACH)
        // one of the speaker's kin ("my sister ... her name") is a person too; the family of "married" is not one
        && (m.name.is_some() || m.id.is_some() || named.is_none_or(|n| n > m.ago)
            && (is_trade(m.concept) || matches!(m.concept.kin(), Concept::Spouse | Concept::Child | Concept::Parent | Concept::Sibling)))
        && !m.name.as_deref().is_some_and(|n| talks(n));
    let (person, person_amb) = pick_kind(cx, a_person);
    let (plural, plural_amb) = pick_kind(cx, |m| m.kind == Kind::Thing && m.plural && pointable(m.concept));
    let ago = |m: &Option<Mention>| m.as_ref().map(|m| m.ago);
    let nearer = |a: Option<u8>, b: Option<u8>| a.is_some_and(|a| b.is_none_or(|b| a < b));
    let place_nearer = nearer(ago(&place), ago(&thing));
    let trade = cx.mentions.iter().find(|m| m.kind == Kind::Person && is_trade(m.concept)).map(|m| m.ago);
    let work_nearer = nearer(trade, ago(&thing)) && nearer(trade, ago(&place));
    // a room asked about after the last goods is what a price or a purchase is of
    let room = lodging.filter(|r| !nearer(ago(&thing), Some(r.ago)));

    // the last line told what happened: a claim of the past whose event is no state (`mcl::implied`)
    let told_of_a_deed = cx.last.as_ref().filter(|u| u.act == Act::Assert).and_then(|u| u.content.as_ref()).is_some_and(told_as_news);

    let mut used_thing = false;
    let mut used_place = false;
    let mut used_person = false;
    let mut used_plural = false;

    // "What will you give me if I kill it?": what is killed or hunted is a beast spoken of, when one was
    let (beast, _) = pick_kind(cx, |m| m.kind == Kind::Thing && is_beast(m.concept));

    let mut fix = |c: &mut Content, act: Act, track: bool| {
        if c.pred == Concept::Kill && (c.patient == Arg::Third(2) || unnamed_killed(c)) {
            if let Some(m) = &beast {
                c.patient = thing_arg_in(m, cx);
                c.thing = Arg::None;
            }
        }
        // "How much?" after goods
        if act == Act::AskWh(Wh::HowMuch) && c.pred == Concept::Cost && c.thing == Arg::None {
            if let Some(m) = room.as_ref().or(thing.as_ref()) {
                c.thing = thing_arg_in(m, cx);
                if track {
                    used_thing = true;
                }
            }
        }
        let expletive = super::read::expletive_it(act, c) || impersonal(c);
        let to_place = wants_place(c);
        // a price, a purchase and a sale are of goods, however near a place was named
        let trades = matches!(c.pred, Concept::Cost | Concept::Buy | Concept::Sell | Concept::Pay | Concept::Give | Concept::Take | Concept::Have);
        // "Is it hard work?", "Is it a good job?": what is said to be work is the work
        let classed_work = c.pred == Concept::Be && matches!(c.thing, Arg::Thing { concept: Concept::Work | Concept::Job, .. });
        let of_work = classed_work || work_nearer && wants_work(c);
        // what is killed is a creature, so with none spoken of "it" stays open
        let of_creature = c.pred == Concept::Kill;
        let remark = act == Act::Assert && c.pred == Concept::Be && c.agent == Arg::Third(2) && (c.quality.is_some() || (c.thing == Arg::None && c.place == Arg::None));
        // "How do I get there?": the place left open by "there" is the place last spoken of
        let asks_where = c.pred == Concept::Be && c.place == Arg::Asked;
        // "Who works there?": as the place of anything else
        let spoken_place = matches!(c.place, Arg::Thing { concept: Concept::Place, det: Det::The, referent: None });
        // "Is it true?" and "Who told you that?" mean what was said, not a thing or a place
        let of_claim = c.pred == Concept::Be && c.quality == Some(Quality::Right) || matches!(c.pred, Concept::Tell | Concept::Say) && c.thing == Arg::Third(2)
            // "Who did it?", "Where did it happen?": what one does or what happens is a deed, never a place or a thing
            || matches!(c.pred, Concept::Do | Concept::Happen) && c.thing == Arg::Third(2)
            // "Did you see it?" after news: "it" is what was just told, which is no thing of the list
            || c.pred == Concept::See && c.thing == Arg::Third(2) && told_of_a_deed
            // "Is it quiet here?": "it" with a quality of a place said is the place around, never the last thing named
            || c.pred == Concept::Be && c.quality.is_some() && c.frame.as_ref().is_some_and(|f| f.message.as_deref().is_some_and(said_of_a_place));
        each_arg(c, &mut |x| match x {
            Arg::Thing { concept: Concept::Place, det: Det::The, referent: None } if (asks_where || spoken_place) && place.is_some() => {
                if let Some(m) = &place {
                    *x = thing_arg_in(m, cx);
                    if track {
                        used_place = true;
                    }
                }
            }
            Arg::Third(2) if of_work => *x = Arg::Thing { concept: Concept::Job, det: Det::The, referent: None },
            Arg::Third(2) if !expletive && !of_claim && !of_creature => {
                let (spot, spot_amb) = if to_place { (&place, place_amb) } else { (&nearby, nearby_amb) };
                let place_first = to_place || place_nearer && !trades;
                match (room.as_ref().filter(|_| trades), &thing, spot) {
                    (Some(m), _, _) => {
                        *x = thing_arg_in(m, cx);
                        used_thing |= track;
                    }
                    (None, _, Some(m)) if place_first || thing.is_none() => {
                        if !(remark && spot_amb) {
                            *x = thing_arg_in(m, cx);
                            used_place |= track;
                        }
                    }
                    (None, Some(m), _) => {
                        if !(remark && thing_amb) {
                            *x = thing_arg_in(m, cx);
                            used_thing |= track;
                        }
                    }
                    (None, None, _) => {}
                }
            }
            Arg::Third(0 | 1) => match &person {
                // two fit: the pronoun stays open, so the listener asks who is meant
                Some(_) if person_amb => {}
                Some(m) => {
                    *x = person_arg_in(m, cx);
                    used_person |= track;
                }
                None => {}
            },
            // "they" are people, and things where goods are priced, bought or sold, or nobody stands by
            Arg::Third(3) => {
                if let Some(m) = person.as_ref().filter(|_| !trades || plural.is_none()) {
                    *x = person_arg_in(m, cx);
                } else if let Some(m) = &plural {
                    *x = thing_arg_in(m, cx);
                    if track {
                        used_plural = true;
                    }
                }
            }
            _ => {}
        });
        // "Who is she?" after resolving to a person's name asks who that person is, like "Who is Hera?".
        if act == Act::AskWh(Wh::Who)
            && c.pred == Concept::Name
            && c.agent == Arg::None
            && matches!(c.owner, Arg::Name(_))
            && c.thing == Arg::Asked
        {
            c.pred = Concept::Be;
            c.agent = std::mem::replace(&mut c.owner, Arg::None);
        }
    };

    // the clauses joined to the main one ("if I kill it") point as it does
    let mut both = |u: &mut Utterance, track: bool| {
        let act = u.act;
        let Some(c) = &mut u.content else { return };
        fix(c, act, track);
        if let Some(link) = &mut c.link {
            for other in &mut link.others {
                fix(other, Act::Assert, track);
            }
        }
    };
    for (i, r) in a.readings.iter_mut().enumerate() {
        both(&mut r.utt, i == 0);
    }
    for r in a.sentences.iter_mut().chain(a.alternatives.iter_mut()) {
        both(&mut r.utt, false);
    }
    if (used_thing && thing_amb)
        || (used_place && place_amb)
        || (used_person && person_amb)
        || (used_plural && plural_amb)
    {
        a.ambiguous_ref = true;
    }
}
