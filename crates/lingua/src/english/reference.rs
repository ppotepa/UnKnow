//! Reference to the context (packet 5L5): what was mentioned becomes records, and the reader
//! resolves what points back to them.
//!
//! [`note`] turns an utterance into [`Mention`] records, newest first: the people it names, the
//! things it speaks of with the price said of them, and a refusal as a whole. The reader's
//! [`resolve`] and [`fill`] read the follow-ups of a conversation against those records and the
//! last line:
//!
//! * "And you?" is the last question asked of the speaker, turned to the listener;
//! * "Why not?" asks the reason of the last refusal;
//! * "the cheaper one", "the other one", "the first one" pick one of the things mentioned;
//! * "it", "he", "she", "they" left unresolved by the parser take the newest record that fits;
//! * "How much?" after a mention of goods asks the price of those goods.
//!
//! Nothing is guessed: with no record, or two that fit equally, the reading keeps the pronoun
//! (`Arg::Third`) or marks the line `ambiguous_ref`, and the repair question "Which one do you
//! mean?" is asked.

use super::*;

/// What a mention is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Person,
    Place,
    Thing,
    /// A sum said without a thing.
    Price,
    /// A refusal, kept whole in [`Mention::said`].
    Refusal,
}

/// One record of what was spoken of.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mention {
    pub kind: Kind,
    pub concept: Concept,
    pub name: Option<String>,
    pub id: Option<u32>,
    /// The price said of the thing.
    pub coins: Option<u32>,
    /// More than one of it was spoken of.
    pub plural: bool,
    /// The utterance itself, for a refusal.
    pub said: Option<Box<Utterance>>,
}

/// How many records a context keeps.
pub const KEEP: usize = 12;

fn mention(kind: Kind, concept: Concept) -> Mention {
    Mention { kind, concept, name: None, id: None, coins: None, plural: false, said: None }
}

fn is_person_concept(c: Concept) -> bool {
    super::lexicon::is_person(c) && c != Concept::Person
}

fn is_place_concept(c: Concept) -> bool {
    c != Concept::Place
        && matches!(crate::mcl::legend::get(c.mcl()).map(|e| e.class), Some(crate::mcl::legend::Class::Place))
}

fn is_time_concept(c: Concept) -> bool {
    matches!(crate::mcl::legend::get(c.mcl()).map(|e| e.class), Some(crate::mcl::legend::Class::Time))
        || matches!(
            c,
            Concept::Day
                | Concept::Tomorrow
                | Concept::Today
                | Concept::Yesterday
                | Concept::Morning
                | Concept::Evening
                | Concept::Night
                | Concept::Week
                | Concept::Year
                | Concept::Noon
                | Concept::Earlier
        )
}

fn kind_of_arg(a: &Arg) -> Option<Kind> {
    match a {
        Arg::Name(_) => Some(Kind::Person),
        Arg::Thing { concept, .. } => {
            if is_person_concept(*concept) {
                Some(Kind::Person)
            } else if is_place_concept(*concept) {
                Some(Kind::Place)
            } else if *concept != Concept::Coin && !is_time_concept(*concept) {
                Some(Kind::Thing)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn collect_clause_mentions(c: &Content, out: &mut Vec<Mention>) {
    if super::speech::stated_age(c).is_some() {
        return;
    }
    let start = out.len();
    let priced = matches!(c.pred, Concept::Cost | Concept::Sell | Concept::Buy);
    for (slot, arg) in [(0, &c.agent), (1, &c.patient), (2, &c.thing), (3, &c.place), (4, &c.owner)] {
        match arg {
            Arg::Name(n) => {
                let mut m = if slot == 3 && !matches!(c.pred, Concept::Go | Concept::Come) {
                    mention(Kind::Place, Concept::Place)
                } else {
                    mention(Kind::Person, Concept::Man)
                };
                m.name = Some(n.clone());
                if !out.iter().any(|o| same(o, &m)) {
                    out.push(m);
                }
            }
            Arg::Thing { concept, det, referent } => {
                let kind = if is_person_concept(*concept) {
                    Kind::Person
                } else if slot == 3 || is_place_concept(*concept) {
                    Kind::Place
                } else {
                    Kind::Thing
                };
                let mut m = mention(kind, *concept);
                m.id = *referent;
                m.plural = kind == Kind::Thing
                    && (c.qty.is_some_and(|q| q > 1) || (*det == Det::Bare && !super::lexicon::entry(*concept).mass));
                if priced && kind == Kind::Thing {
                    m.coins = c.coins;
                }
                if !out.iter().any(|o| same(o, &m)) {
                    out.push(m);
                }
            }
            _ => {}
        }
    }
    // Copular identification ("Hera is the farmer.", "The farmer is Hera.") names one person, not two.
    if c.link.is_none() && matches!(c.pred, Concept::Be | Concept::Name) {
        let added = &out[start..];
        let persons: Vec<usize> = added
            .iter()
            .enumerate()
            .filter(|(_, m)| m.kind == Kind::Person)
            .map(|(i, _)| start + i)
            .collect();
        if let [i, j] = persons.as_slice() {
            let (a, b) = (&out[*i], &out[*j]);
            if (a.name.is_some() && b.name.is_none() && b.concept != Concept::Man)
                || (b.name.is_some() && a.name.is_none() && a.concept != Concept::Man)
            {
                let concept = if a.name.is_none() { a.concept } else { b.concept };
                let name = a.name.clone().or_else(|| b.name.clone());
                let id = a.id.or(b.id);
                out.remove(*j);
                out[*i].concept = concept;
                out[*i].name = name;
                out[*i].id = id;
            }
        }
    }
    if let (Some(coins), false) = (c.coins, out[start..].iter().any(|m| m.coins.is_some())) {
        let mut m = mention(Kind::Price, Concept::Cost);
        m.coins = Some(coins);
        out.push(m);
    }
    if let Some(link) = &c.link {
        for other in &link.others {
            collect_clause_mentions(other, out);
        }
    }
}

/// The records an utterance makes, in the order of its roles.
pub fn mentions_of(u: &Utterance) -> Vec<Mention> {
    let mut out = Vec::new();
    if u.act == Act::Refuse || u.content.as_ref().is_some_and(|c| c.neg && u.act == Act::Assert) {
        let mut m = mention(Kind::Refusal, u.content.as_ref().map_or(Concept::Do, |c| c.pred));
        m.said = Some(Box::new(u.clone()));
        out.push(m);
    }
    if let Some(c) = &u.content {
        collect_clause_mentions(c, &mut out);
    }
    out
}

fn same(a: &Mention, b: &Mention) -> bool {
    if a.kind != b.kind || a.kind == Kind::Refusal || a.kind == Kind::Price {
        return false;
    }
    let ids_ok = a.id == b.id || a.id.is_none() || b.id.is_none();
    if !ids_ok || a.concept != b.concept {
        return false;
    }
    if a.name == b.name {
        return true;
    }
    a.kind == Kind::Person && a.concept != Concept::Man && (a.name.is_none() || b.name.is_none())
}

/// Adds what the utterance mentions to the records, newest first: a thing mentioned again moves to
/// the front and keeps the price it had when the new mention gives none.
pub fn note(records: &mut Vec<Mention>, u: &Utterance) {
    for mut m in mentions_of(u).into_iter().rev() {
        if let Some(at) = records.iter().position(|o| same(o, &m)) {
            let old = records.remove(at);
            m.coins = m.coins.or(old.coins);
            m.id = m.id.or(old.id);
            m.name = m.name.or(old.name);
            m.plural |= old.plural;
        }
        records.insert(0, m);
    }
    records.truncate(KEEP);
}

fn lower_words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

fn reading(act: Act, content: Option<Content>, confidence: u8) -> Analysis {
    let r = Reading { utt: Utterance { act, content, cue: None }, confidence, certainty: Certainty::Sure };
    Analysis {
        class_only: Vec::new(),
        readings: vec![r.clone()],
        unknown: Vec::new(),
        missing: Vec::new(),
        unsupported: None,
        ambiguous_ref: false,
        sentences: vec![r],
        alternatives: Vec::new(),
        seq: Default::default(),
        marks: Vec::new(),
    }
}

/// The question last asked, with its content, from the last line.
fn last_question(cx: &LanguageContext) -> Option<(Act, Content)> {
    let u = cx.last.as_ref()?;
    matches!(u.act, Act::AskIf | Act::AskWh(_)).then_some(())?;
    Some((u.act, u.content.clone()?))
}

/// The last refusal: the line before, or the newest one recorded.
fn last_refusal(cx: &LanguageContext) -> Option<Utterance> {
    if let Some(u) = cx.last.as_ref().filter(|u| u.act == Act::Refuse || u.content.as_ref().is_some_and(|c| c.neg && u.act == Act::Assert)) {
        return Some(u.clone());
    }
    cx.mentions.iter().find(|m| m.kind == Kind::Refusal).and_then(|m| m.said.as_deref().cloned())
}

/// What the second person of a question asked of the speaker becomes, turned to the listener: the
/// same question; the first person of the old line, who was the asker, is the listener now.
fn turned(c: &Content) -> Content {
    let swap = |a: &Arg| match a {
        Arg::Speaker => Arg::Addressee,
        a => a.clone(),
    };
    let mut k = c.clone();
    k.agent = swap(&c.agent);
    k.patient = swap(&c.patient);
    k.thing = swap(&c.thing);
    k.owner = swap(&c.owner);
    k
}

/// A noun-less comparison word and what it picks among the things mentioned.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Cheapest,
    Dearest,
    Other,
    First,
    Second,
    Last,
}

fn pick_of(w: &str) -> Option<Pick> {
    Some(match w {
        "cheaper" | "cheapest" => Pick::Cheapest,
        "dearer" | "pricier" | "dearest" | "priciest" => Pick::Dearest,
        "other" | "another" => Pick::Other,
        "first" => Pick::First,
        "second" => Pick::Second,
        "last" => Pick::Last,
        _ => return None,
    })
}

/// The span of words "the cheaper one", "the other one", "the more expensive one" ... in a line:
/// the index of "the", the index after the span, the pick.
fn comparison(w: &[String]) -> Option<(usize, usize, Pick)> {
    for i in 0..w.len() {
        let article = w[i].as_str();
        if !matches!(article, "the" | "that" | "this" | "a" | "an") {
            continue;
        }
        let mut j = i + 1;
        let pick = if w.get(j).is_some_and(|x| x == "more") && w.get(j + 1).is_some_and(|x| matches!(x.as_str(), "expensive" | "costly")) {
            j += 2;
            Pick::Dearest
        } else if w.get(j).is_some_and(|x| x == "less") && w.get(j + 1).is_some_and(|x| x == "expensive") {
            j += 2;
            Pick::Cheapest
        } else if let Some(p) = w.get(j).and_then(|x| pick_of(x)) {
            j += 1;
            p
        } else {
            continue;
        };
        // "a"/"an" only with a price word: "a cheaper one", never "a first one" or "a other one"
        if matches!(article, "a" | "an") && !matches!(pick, Pick::Cheapest | Pick::Dearest) {
            continue;
        }
        if w.get(j).is_some_and(|x| x == "one" || x == "ones") {
            return Some((i, j + 1, pick));
        }
        // "I want the cheapest.": a price word with no noun after it
        if matches!(pick, Pick::Cheapest | Pick::Dearest) && w.get(j).is_none_or(|x| matches!(x.as_str(), "please" | "then" | "instead")) {
            return Some((i, j, pick));
        }
    }
    None
}

/// The things mentioned, oldest first, one for each referent or concept.
fn things(cx: &LanguageContext) -> Vec<&Mention> {
    let mut v: Vec<&Mention> = Vec::new();
    for m in cx.mentions.iter().filter(|m| m.kind == Kind::Thing) {
        if !v.iter().any(|o| o.concept == m.concept && (o.id == m.id || o.id.is_none() || m.id.is_none())) {
            v.push(m);
        }
    }
    v.reverse();
    v
}

/// What a pick chooses among the things: the one, or none (nothing mentioned) or `Err` for a tie.
fn choose(set: &[&Mention], pick: Pick) -> Result<Option<Mention>, ()> {
    match pick {
        Pick::Cheapest | Pick::Dearest => {
            let priced: Vec<&&Mention> = set.iter().filter(|m| m.coins.is_some()).collect();
            if priced.len() < 2 {
                // a set without prices to compare is no ground to choose
                return Ok(None);
            }
            let want = if pick == Pick::Cheapest { priced.iter().map(|m| m.coins).min().flatten() } else { priced.iter().map(|m| m.coins).max().flatten() };
            let best: Vec<&&&Mention> = priced.iter().filter(|m| m.coins == want).collect();
            if best.len() == 1 { Ok(Some((***best[0]).clone())) } else { Err(()) }
        }
        Pick::Other => match set.len() {
            // the newest is the one in hand; the other is the one before it
            2 => Ok(Some(set[0].clone())),
            0 | 1 => Ok(None),
            _ => Err(()),
        },
        Pick::First => Ok(if set.len() > 1 { set.first().map(|m| (*m).clone()) } else { None }),
        Pick::Second => Ok(set.get(1).map(|m| (*m).clone())),
        Pick::Last => Ok(if set.len() > 1 { set.last().map(|m| (*m).clone()) } else { None }),
    }
}

/// The things spoken of as arguments, the newest first (for a pronoun that two of them fit).
pub(super) fn candidates(cx: &LanguageContext) -> Vec<Arg> {
    things(cx).into_iter().rev().map(thing_arg).collect()
}

fn thing_arg(m: &Mention) -> Arg {
    if let Some(n) = &m.name {
        return Arg::Name(n.clone());
    }
    Arg::Thing { concept: m.concept, det: Det::The, referent: m.id }
}

fn thing_arg_in(m: &Mention, cx: &LanguageContext) -> Arg {
    if let Some(n) = &m.name {
        return Arg::Name(n.clone());
    }
    let id = m.id.or_else(|| {
        cx.referents.iter().rev().find(|r| !r.person && r.concept == m.concept).map(|r| r.id)
    });
    Arg::Thing { concept: m.concept, det: Det::The, referent: id }
}

fn person_arg_in(m: &Mention, cx: &LanguageContext) -> Arg {
    if let Some(n) = &m.name {
        return Arg::Name(n.clone());
    }
    let id = m.id.or_else(|| {
        cx.referents.iter().rev().find(|r| r.person && r.concept == m.concept).map(|r| r.id)
    });
    Arg::Thing { concept: m.concept, det: Det::The, referent: id }
}

/// Distinct mentions matching `keep`, newest first, scored with integer salience and margin:
/// one candidate in focus wins; two candidates introduced in the same turn (or unseparated by
/// the last line) return `ambiguous = true` so the reader asks rather than guessing.
fn pick_kind(cx: &LanguageContext, keep: impl Fn(&Mention) -> bool) -> (Option<&Mention>, bool) {
    let mut cands: Vec<&Mention> = Vec::new();
    for m in cx.mentions.iter().filter(|m| keep(m)) {
        if !cands.iter().any(|o| same(o, m)) {
            cands.push(m);
        }
    }
    if cands.is_empty() {
        return (None, false);
    }
    if cands.len() == 1 {
        return (Some(cands[0]), false);
    }
    let last_ms = cx.last.as_ref().map(mentions_of).unwrap_or_default();
    let denied_in_last = cx
        .last
        .as_ref()
        .and_then(|u| u.content.as_ref())
        .is_some_and(|c| c.neg && matches!(c.pred, Concept::Have | Concept::Sell));
    let has_priced_alt = |m: &Mention| {
        m.kind == Kind::Thing && cands.iter().any(|o| !same(o, m) && o.coins.is_some())
    };
    let mut scored: Vec<(i32, usize, &Mention)> = cands
        .iter()
        .enumerate()
        .map(|(idx, &m)| {
            let recency = 70i32 - (idx as i32 * 4);
            let mentioned_last = last_ms.iter().any(|lm| keep(lm) && same(lm, m));
            let in_last = if mentioned_last && denied_in_last && m.kind == Kind::Thing {
                if has_priced_alt(m) { -20 } else { 0 }
            } else if mentioned_last {
                40
            } else {
                0
            };
            (recency + in_last, idx, m)
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let margin = scored[0].0 - scored[1].0;
    (Some(scored[0].2), margin < 15)
}

fn price_followup(m: &Mention, amb: bool, cx: &LanguageContext) -> Analysis {
    let mut c = Content::new(Concept::Cost);
    c.thing = thing_arg_in(m, cx);
    let mut a = reading(Act::AskWh(Wh::HowMuch), Some(c), if amb { 60 } else { 85 });
    a.ambiguous_ref = amb;
    a
}

fn orig_words(text: &str) -> Vec<String> {
    super::token::tokenize(text)
        .into_iter()
        .filter(|t| matches!(t.k, super::token::TK::Word | super::token::TK::Num(_)))
        .map(|t| t.orig)
        .collect()
}

fn qud_noun_arg(span: &[String], cx: &LanguageContext) -> Option<Arg> {
    if span.is_empty() || span.len() > 2 {
        return None;
    }
    let lc: Vec<String> = span.iter().map(|s| s.to_lowercase()).collect();
    if lc.iter().any(|w| {
        matches!(
            w.as_str(),
            "i" | "me" | "you" | "he" | "him" | "she" | "her" | "it" | "we" | "us" | "they" | "them"
                | "this" | "that" | "these" | "those" | "here" | "there" | "one" | "ones"
        ) || super::lexicon::number_word(w).is_some()
            || w.chars().all(|c| c.is_ascii_digit())
    }) {
        return None;
    }
    if lc[0].ends_with("ing") && super::lexicon::lookup(&lc[0]).noun.is_none() {
        return None;
    }
    let arg = super::read::arg_of_text(span, cx)?;
    let kind = kind_of_arg(&arg)?;
    if let Arg::Thing { concept: Concept::Road, .. } = arg {
        let place_turn = cx.last.as_ref().and_then(|u| u.content.as_ref()).is_some_and(|c| {
            c.pred == Concept::Be && (c.place != Arg::None || matches!(kind_of_arg(&c.agent), Some(Kind::Place)))
        });
        if !place_turn {
            return None;
        }
    }
    let _ = kind;
    Some(arg)
}

fn resolve_qud_fragment(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let last_u = cx.last.as_ref()?;
    if !text.trim_end().ends_with('?') {
        return None;
    }
    let ow = orig_words(text);
    let lw: Vec<String> = ow.iter().map(|s| s.to_lowercase()).collect();
    let span = if lw.first().map(String::as_str) == Some("and") {
        &ow[1..]
    } else if lw.len() >= 3 && matches!(lw[0].as_str(), "what" | "how") && lw[1] == "about" {
        &ow[2..]
    } else {
        return None;
    };
    let new_arg = qud_noun_arg(span, cx)?;
    let new_kind = kind_of_arg(&new_arg)?;

    if let Some((q_act, mut qc)) = last_question(cx) {
        qc.coins = None;
        qc.link = None;
        qc.frame = None;
        if qc.pred == Concept::Tell && q_act == Act::Request && qc.agent == Arg::Addressee && qc.patient == Arg::Speaker {
            qc.thing = new_arg;
        } else if new_kind == Kind::Person && !matches!(qc.patient, Arg::None | Arg::Speaker | Arg::Addressee) {
            qc.patient = new_arg;
        } else if !matches!(qc.thing, Arg::None | Arg::Asked) {
            qc.thing = new_arg;
        } else if new_kind == Kind::Place && !matches!(qc.place, Arg::None | Arg::Asked) {
            qc.place = new_arg;
        } else if !matches!(qc.agent, Arg::None | Arg::Speaker | Arg::Addressee | Arg::Asked) {
            qc.agent = new_arg;
        } else {
            qc.thing = new_arg;
        }
        return Some(reading(q_act, Some(qc), 85));
    }

    let (q_act, q_content) = match &last_u.content {
        Some(lc) if lc.pred == Concept::Cost => {
            let mut k = Content::new(Concept::Cost);
            k.thing = new_arg;
            (Act::AskWh(Wh::HowMuch), k)
        }
        Some(lc) if matches!(lc.pred, Concept::Have | Concept::Sell | Concept::Own | Concept::Give | Concept::Buy | Concept::Take | Concept::Steal) && new_kind == Kind::Thing => {
            let mut k = Content::new(Concept::Have);
            k.agent = Arg::Addressee;
            k.thing = new_arg;
            (Act::AskIf, k)
        }
        Some(lc) if lc.pred == Concept::Be && matches!(lc.quality, Some(Quality::Far | Quality::Near)) && new_kind == Kind::Place => {
            let mut k = Content::new(Concept::Be);
            k.agent = new_arg;
            k.quality = lc.quality;
            (Act::AskIf, k)
        }
        Some(lc)
            if lc.pred == Concept::Be
                && (lc.place != Arg::None || matches!(kind_of_arg(&lc.agent), Some(Kind::Place)) || new_kind == Kind::Place)
                && matches!(new_kind, Kind::Place | Kind::Person) =>
        {
            let mut k = Content::new(Concept::Be);
            k.agent = new_arg;
            k.place = Arg::Asked;
            (Act::AskWh(Wh::Where), k)
        }
        Some(lc) if lc.pred == Concept::Know && new_kind == Kind::Person => {
            let mut k = Content::new(Concept::Know);
            k.agent = Arg::Addressee;
            k.patient = new_arg;
            (Act::AskIf, k)
        }
        Some(lc) if lc.pred == Concept::WorkV && new_kind == Kind::Place => {
            let mut k = Content::new(Concept::WorkV);
            k.agent = Arg::Asked;
            k.place = new_arg;
            (Act::AskWh(Wh::Who), k)
        }
        _ => match new_kind {
            Kind::Place => {
                let mut k = Content::new(Concept::Be);
                k.agent = new_arg;
                k.place = Arg::Asked;
                (Act::AskWh(Wh::Where), k)
            }
            Kind::Person => {
                let mut k = Content::new(Concept::Know);
                k.agent = Arg::Addressee;
                k.patient = new_arg;
                (Act::AskIf, k)
            }
            _ => {
                let mut k = Content::new(Concept::Have);
                k.agent = Arg::Addressee;
                k.thing = new_arg;
                (Act::AskIf, k)
            }
        },
    };
    Some(reading(q_act, Some(q_content), 85))
}

fn resolve_or_choice(text: &str, cx: &LanguageContext) -> Option<Analysis> {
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
                Some(u) => reading(Act::AskWh(Wh::Why), u.content, 85),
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
                return Some(price_followup(m, amb, cx));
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
                return Some(price_followup(m, amb, cx));
            }
        }
        _ => {}
    }
    if let Some((from, to, pick)) = comparison(&w) {
        return Some(compare(&w, from, to, pick, cx));
    }
    if let Some(a) = resolve_qud_fragment(text, cx) {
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
fn compare(w: &[String], from: usize, to: usize, pick: Pick, cx: &LanguageContext) -> Analysis {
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

fn each_arg(c: &mut Content, f: &mut dyn FnMut(&mut Arg)) {
    for a in [&mut c.agent, &mut c.patient, &mut c.thing, &mut c.owner, &mut c.place] {
        f(a);
    }
}

fn replace_third(u: &mut Utterance, n: u8, with: &Arg) {
    if let Some(c) = &mut u.content {
        each_arg(c, &mut |a| {
            if *a == Arg::Third(n) {
                *a = with.clone();
            }
        });
    }
}

/// Resolves what the parser left as a pronoun or a bare price question, from the records: "it" is
/// the newest thing (or place, for distance), "he" and "she" the newest person, "they" the newest
/// plural thing, and "How much?" asks the price of the newest thing. A pronoun with no record
/// stays. Never replaces what the parser resolved.
pub fn fill(a: &mut Analysis, cx: &LanguageContext) {
    if cx.mentions.is_empty() {
        return;
    }
    let (thing, thing_amb) = pick_kind(cx, |m| m.kind == Kind::Thing);
    let (place, place_amb) = pick_kind(cx, |m| m.kind == Kind::Place);
    let (person, person_amb) = pick_kind(cx, |m| m.kind == Kind::Person);
    let (plural, plural_amb) = pick_kind(cx, |m| m.kind == Kind::Thing && m.plural);

    let mut used_thing = false;
    let mut used_place = false;
    let mut used_person = false;
    let mut used_plural = false;

    let mut fix = |u: &mut Utterance, track: bool| {
        let act = u.act;
        let Some(c) = &mut u.content else { return };
        // "How much?" after goods
        if act == Act::AskWh(Wh::HowMuch) && c.pred == Concept::Cost && c.thing == Arg::None {
            if let Some(m) = thing {
                c.thing = thing_arg_in(m, cx);
                if track {
                    used_thing = true;
                }
            }
        }
        let expletive = super::read::expletive_it(act, c);
        let wants_place = (c.pred == Concept::Be
            && (matches!(c.quality, Some(Quality::Far | Quality::Near | Quality::Shut))
                || matches!(c.agent, Arg::Thing { concept: Concept::Distance, .. })))
            || c.pred == Concept::Open;
        each_arg(c, &mut |x| match x {
            Arg::Third(2) if !expletive => {
                if wants_place {
                    if let Some(m) = place {
                        *x = thing_arg_in(m, cx);
                        if track {
                            used_place = true;
                        }
                    } else if let Some(m) = thing {
                        *x = thing_arg_in(m, cx);
                        if track {
                            used_thing = true;
                        }
                    }
                } else if let Some(m) = thing {
                    *x = thing_arg_in(m, cx);
                    if track {
                        used_thing = true;
                    }
                } else if let Some(m) = place {
                    *x = thing_arg_in(m, cx);
                    if track {
                        used_place = true;
                    }
                }
            }
            Arg::Third(0 | 1) => {
                if let Some(m) = person {
                    *x = person_arg_in(m, cx);
                    if track {
                        used_person = true;
                    }
                }
            }
            Arg::Third(3) => {
                if let Some(m) = plural {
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

    for (i, r) in a.readings.iter_mut().enumerate() {
        fix(&mut r.utt, i == 0);
    }
    for r in a.sentences.iter_mut().chain(a.alternatives.iter_mut()) {
        fix(&mut r.utt, false);
    }
    if (used_thing && thing_amb)
        || (used_place && place_amb)
        || (used_person && person_amb)
        || (used_plural && plural_amb)
    {
        a.ambiguous_ref = true;
    }
}

#[cfg(test)]
mod focus_qud_tests {
    use super::*;

    fn record(cx: &mut LanguageContext, line: &str) -> Analysis {
        let a = Engine.analyze(line, cx);
        let u = a.readings.first().unwrap_or_else(|| panic!("{line}: no reading")).utt.clone();
        note(&mut cx.mentions, &u);
        cx.last = Some(u);
        a
    }

    #[test]
    fn a_spoken_age_cannot_take_a_persons_pronoun() {
        let mut cx = LanguageContext::everything();
        record(&mut cx, "Do you know the smith?");
        let name = say::Say::new(Act::Assert, Concept::Be).agent(say::Np::Speaker)
            .thing(say::Np::Name("Jon".into())).plan();
        let ages = [super::speech::age_plan(47, true, Register::Plain),
            super::speech::age_plan(35, false, Register::Plain), name];
        for (i, plan) in ages.into_iter().enumerate() {
            let u = plan.utt;
            note(&mut cx.mentions, &u);
            cx.last = Some(u);
            let expected = if i == 2 {
                Arg::Name("Jon".into())
            } else {
                Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None }
            };
            let a = Engine.analyze("Where is he?", &cx);
            assert!(!a.ambiguous_ref && !a.readings.is_empty(), "{i}: {a:?}");
            assert_eq!(a.readings[0].utt.content.as_ref().unwrap().agent, expected);
        }
    }

    #[test]
    fn trade_person_resolves_he_for_where_and_what_is_he_like() {
        let mut cx = LanguageContext::everything();
        let a0 = record(&mut cx, "Do you know the smith?");
        assert!(a0.unsupported.is_none());
        assert!(cx.mentions.iter().any(|m| m.kind == Kind::Person && m.concept == Concept::Smith));

        let a1 = Engine.analyze("Where is he?", &cx);
        assert!(!a1.ambiguous_ref && a1.unsupported.is_none());
        let u1 = &a1.readings[0].utt;
        let c1 = u1.content.as_ref().unwrap();
        assert_eq!(u1.act, Act::AskWh(Wh::Where));
        assert_eq!(c1.pred, Concept::Be);
        assert_eq!(c1.agent, Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None });
        assert_eq!(c1.place, Arg::Asked);

        let a2 = Engine.analyze("What is he like?", &cx);
        assert!(!a2.ambiguous_ref && a2.unsupported.is_none());
        let u2 = &a2.readings[0].utt;
        let c2 = u2.content.as_ref().unwrap();
        assert_eq!(u2.act, Act::Request);
        assert_eq!((c2.pred, &c2.agent, &c2.patient), (Concept::Tell, &Arg::Addressee, &Arg::Speaker));
        assert_eq!(c2.thing, Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None });

        let a3 = Engine.analyze("What is the smith like?", &LanguageContext::everything());
        assert_eq!(
            a3.readings[0].utt.content.as_ref().unwrap().thing,
            Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None }
        );
        let a4 = Engine.analyze("What do you think of him?", &cx);
        assert_eq!(
            a4.readings[0].utt.content.as_ref().unwrap().thing,
            Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None }
        );

        record(&mut cx, "Who is the farmer?");
        record(&mut cx, "Hera is the farmer.");
        let a5 = Engine.analyze("Where is she now?", &cx);
        assert!(!a5.ambiguous_ref);
        assert_eq!(a5.readings[0].utt.content.as_ref().unwrap().agent, Arg::Name("Hera".into()));
        let a6 = Engine.analyze("Who is she?", &cx);
        assert!(!a6.ambiguous_ref);
        let c6 = a6.readings[0].utt.content.as_ref().unwrap();
        assert_eq!((c6.pred, &c6.agent, &c6.thing), (Concept::Be, &Arg::Name("Hera".into()), &Arg::Asked));
    }

    #[test]
    fn place_focus_resolves_is_it_far_and_who_works_there() {
        let mut cx = LanguageContext::everything();
        let a0 = record(&mut cx, "Where is the inn?");
        assert!(a0.unsupported.is_none());
        assert!(cx.mentions.iter().any(|m| m.kind == Kind::Place && m.concept == Concept::Inn));

        let a1 = Engine.analyze("Is it far?", &cx);
        assert!(!a1.ambiguous_ref && a1.unsupported.is_none());
        let u1 = &a1.readings[0].utt;
        let c1 = u1.content.as_ref().unwrap();
        assert_eq!((u1.act, c1.pred, c1.quality), (Act::AskIf, Concept::Be, Some(Quality::Far)));
        assert_eq!(c1.agent, Arg::Thing { concept: Concept::Inn, det: Det::The, referent: None });

        let a_far = Engine.analyze("How far is it?", &cx);
        assert_eq!(
            a_far.readings[0].utt.content.as_ref().unwrap().place,
            Arg::Thing { concept: Concept::Inn, det: Det::The, referent: None }
        );

        let a2 = Engine.analyze("Who works there?", &cx);
        assert!(!a2.ambiguous_ref && a2.unsupported.is_none());
        let u2 = &a2.readings[0].utt;
        let c2 = u2.content.as_ref().unwrap();
        assert_eq!((u2.act, c2.pred, &c2.agent), (Act::AskWh(Wh::Who), Concept::WorkV, &Arg::Asked));
        assert_eq!(c2.place, Arg::Thing { concept: Concept::Inn, det: Det::The, referent: None });
    }

    #[test]
    fn plural_they_and_that_resolve_price_followup() {
        let mut cx = LanguageContext::everything();
        record(&mut cx, "Do you sell axes?");
        let a1 = Engine.analyze("How much are they?", &cx);
        assert!(!a1.ambiguous_ref && a1.unsupported.is_none());
        let u1 = &a1.readings[0].utt;
        let c1 = u1.content.as_ref().unwrap();
        assert_eq!((u1.act, c1.pred), (Act::AskWh(Wh::HowMuch), Concept::Cost));
        assert_eq!(c1.thing, Arg::Thing { concept: Concept::Axe, det: Det::The, referent: None });

        record(&mut cx, "Do you have a knife?");
        let a2 = Engine.analyze("How much is that?", &cx);
        assert!(!a2.ambiguous_ref && a2.unsupported.is_none());
        let u2 = &a2.readings[0].utt;
        let c2 = u2.content.as_ref().unwrap();
        assert_eq!((u2.act, c2.pred), (Act::AskWh(Wh::HowMuch), Concept::Cost));
        assert_eq!(c2.thing, Arg::Thing { concept: Concept::Knife, det: Det::The, referent: None });
    }

    #[test]
    fn qud_fragment_and_the_meat_reuses_open_question() {
        let mut cx = LanguageContext::everything();
        record(&mut cx, "Do you have bread?");
        let a1 = Engine.analyze("And the meat?", &cx);
        assert!(a1.unsupported.is_none() && a1.unknown.is_empty());
        let u1 = &a1.readings[0].utt;
        let c1 = u1.content.as_ref().unwrap();
        assert_eq!((u1.act, c1.pred), (Act::AskIf, Concept::Have));
        assert!(matches!(c1.thing, Arg::Thing { concept: Concept::Meat, .. }));

        record(&mut cx, "The bread costs 2 coins.");
        let a2 = Engine.analyze("And the meat?", &cx);
        assert!(a2.unsupported.is_none() && a2.unknown.is_empty());
        let u2 = &a2.readings[0].utt;
        let c2 = u2.content.as_ref().unwrap();
        assert_eq!((u2.act, c2.pred), (Act::AskWh(Wh::HowMuch), Concept::Cost));
        assert!(matches!(c2.thing, Arg::Thing { concept: Concept::Meat, .. }));

        let a3 = Engine.analyze("What about the knife?", &cx);
        let u3 = &a3.readings[0].utt;
        assert_eq!(u3.act, Act::AskWh(Wh::HowMuch));
        assert!(matches!(u3.content.as_ref().unwrap().thing, Arg::Thing { concept: Concept::Knife, .. }));

        record(&mut cx, "I don't have meat.");
        let a4 = Engine.analyze("I will take it.", &cx);
        assert!(!a4.ambiguous_ref);
        assert_eq!(
            a4.readings[0].utt.content.as_ref().unwrap().thing,
            Arg::Thing { concept: Concept::Bread, det: Det::The, referent: None }
        );
    }

    #[test]
    fn or_choice_question_parses_and_makes_bare_it_ambiguous() {
        let mut cx = LanguageContext::everything();
        let a1 = record(&mut cx, "Can I buy bread or meat?");
        assert!(a1.unsupported.is_none() && a1.unknown.is_empty());
        assert!(!a1.alternatives.is_empty());
        assert!(cx.mentions.iter().any(|m| m.kind == Kind::Thing && m.concept == Concept::Bread));
        assert!(cx.mentions.iter().any(|m| m.kind == Kind::Thing && m.concept == Concept::Meat));

        let a2 = Engine.analyze("How much is it?", &cx);
        assert!(a2.ambiguous_ref);
        assert_eq!(repair(&a2, &[]), Some(Repair::AmbiguousReferent));

        let mut cx_p = LanguageContext::everything();
        let ap1 = record(&mut cx_p, "Do you know the smith or the farmer?");
        assert!(ap1.unsupported.is_none() && ap1.unknown.is_empty());
        assert!(super::super::adapt::reading_to_mcl(&a1.readings[0]).0.validate().is_ok());
        assert!(super::super::adapt::reading_to_mcl(&ap1.readings[0]).0.validate().is_ok());
        let ap2 = Engine.analyze("Where is he?", &cx_p);
        assert!(ap2.ambiguous_ref);
        assert_eq!(repair(&ap2, &[]), Some(Repair::AmbiguousReferent));
    }
}
