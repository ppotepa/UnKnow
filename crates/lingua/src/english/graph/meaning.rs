//! What a parse means (docs/lingua.md 20.7): the clause of a construction, built by the present clause builder
//! from the words of its slots; the line a construction stands for; or nothing. The slips of a line that is read
//! all the same are named here too.

use super::bind;
use super::classes::{self, Cls, RelationNoun, Word};
use super::verdict::{Slip, SlipKind};
use crate::english::{adapt, frame, speech, Act, Concept, Content, Frame, LanguageContext, Reading, Utterance, Wh};
use crate::english::{Certainty, frame::Clause};
use crate::english::plan::{Modal, Tense as PTense, VerbGroup};
use crate::mcl::{self, Message, Node};
use grammar::{Grammar, Parse, Tree};

/// What a parse means.
pub(super) enum Meaning {
    /// A message, with the reading that says it.
    Reading(Reading, Message),
    /// A line that stands for the parse: the reader reads it as its canonical line.
    Line(String),
    /// Grammatical, and no message of its own ("Yes, I do.").
    Nothing,
}

/// Why a parse means nothing that the reader can take.
pub(super) enum Fail {
    /// A word the grammar could not place, with the class its slot needed.
    Unknown { token: usize, class: String },
    /// A verb whose clause needs a role that is not given: the verb, the role, what follows the verb, and whether
    /// the verb takes an object.
    Needs { verb: &'static str, need: &'static str, bare: Bare, obj: bool },
    /// No message the clause builder can make of the words.
    NoMeaning,
    /// Messages that differ in what they say, each with the reading that says it: the line is a tie for the caller, which
    /// asks or keeps all of them. Never given with the native switch off.
    #[allow(dead_code)] // the callers that ask read it; the others keep the tie
    Conflict(Vec<(Reading, Message)>),
}

/// What the candidates of a clause come to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Choice {
    /// No candidate.
    Nothing,
    /// The candidate at the index: the one the composer words as the line among the equal ones, else the first.
    One(usize),
    /// Candidates that do not say the same (their messages differ in canonical form): none is picked.
    Conflict,
}

/// The candidate a clause is read as. The wording of the line (`worded_as`) chooses only among candidates whose
/// messages are equal; with the native switch on, candidates that differ in meaning are a conflict, never the first.
/// The frame of an intention (`Modality::Intend`, the composer's second way to word a bare past or future, listed after the
/// plain frame by `frames_of`) is no rival reading of the words: it stands aside when a plain frame stands ("I will go.").
pub(super) fn choose(cands: &[(Message, Frame)], text: &str, native: bool) -> Choice {
    let plain = cands.iter().any(|(_, f)| f.modality != mcl::Modality::Intend);
    let rival = |f: &Frame| !(native && plain && f.modality == mcl::Modality::Intend);
    let Some((first, _)) = cands.iter().find(|(_, f)| rival(f)) else { return Choice::Nothing };
    if native && cands.iter().any(|(m, f)| rival(f) && m != first) {
        return Choice::Conflict;
    }
    let at = |worded: bool| cands.iter().position(|(m, f)| rival(f) && (!worded || frame::worded_as(m, text)));
    Choice::One(at(true).or_else(|| at(false)).unwrap_or(0))
}

/// What follows the verb of a clause that lacks a role.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Bare {
    /// Nothing: "I want".
    Nothing,
    /// Only the one it is for: "Give me".
    Recipient,
    /// Something more.
    No,
}

/// The word of token `i` as a clause reads it: as written when it is capitalised, or the first word of the line
/// when it is a name; else lower case.
fn word_text(words: &[Word], i: usize) -> String {
    let w = &words[i];
    if w.cap || (i == 0 && frame::is_name(&w.orig)) {
        w.orig.clone()
    } else {
        w.text.clone()
    }
}

/// The leaves under node `of` in order: each token with the class (or literal) of the leaf.
fn leaves_of(tree: &Tree, of: usize) -> Vec<(usize, &str)> {
    tree.leaves(of)
        .into_iter()
        .filter_map(|i| tree.nodes[i].leaf.as_ref().map(|l| (l.token, tree.nodes[i].sym.as_str())))
        .collect()
}

/// A relational noun in a parsed noun phrase, taken from the lexical metadata of its head.
fn relation_in_np(tree: &Tree, words: &[Word], np: usize) -> Option<RelationNoun> {
    if tree.nodes.get(np)?.sym != "Np" {
        return None;
    }
    let head = tree.kid(np, "h")?;
    // A qualified relation ("previous owner") needs its qualifier.
    // Do not discard it and assert current ownership.
    if ["m", "n", "q"].iter().any(|label| tree.kid(np, label).is_some()) { return None; }
    let cls = leaf_cls(words, tree, head)?;
    if cls.class != "N" {
        return None;
    }
    classes::relation_noun(cls.lemma?)
}

/// The noun phrase selected by a copular predicate, if it is itself a relation noun.
fn relation_in_pred(tree: &Tree, words: &[Word], pred: usize) -> Option<RelationNoun> {
    if tree.nodes.get(pred)?.sym != "Pred" {
        return None;
    }
    let np = tree.nodes[pred].kids.iter().copied().find(|&k| tree.nodes[k].sym == "Np")?;
    relation_in_np(tree, words, np)
}

struct CopulaShape<'a> {
    subject: Option<usize>,
    pred: Option<usize>,
    question_word: Option<&'a str>,
    subject_is_wh: bool,
    kind: &'a str,
    line_asks: bool,
}

/// The sole `of` complement in a relation clause. Requiring one parsed PP and no other root-level tail keeps
/// this relation from swallowing a second complement or an unrelated continuation.
fn relation_complement(tree: &Tree, words: &[Word], prep: &str) -> Option<Vec<String>> {
    if tree.kid(0, "strand").is_some() { return None; }
    let tails: Vec<usize> = tree.nodes[0]
        .kids
        .iter()
        .copied()
        .filter(|&k| tree.nodes[k].label.is_none() && tree.nodes[k].sym != "END" && tree.nodes[k].sym != "PLEASE")
        .collect();
    let [tail] = tails.as_slice() else { return None };
    if tree.nodes[*tail].sym != "Rest" {
        return None;
    }
    let [pp] = tree.nodes[*tail].kids.as_slice() else { return None };
    if tree.nodes[*pp].sym != "Pp" {
        return None;
    }
    let [prep_node, np] = tree.nodes[*pp].kids.as_slice() else { return None };
    if tree.nodes[*prep_node].sym != "PREP"
        || token_of(tree, *prep_node).is_none_or(|t| words[t].text != prep)
        || tree.nodes[*np].sym != "Np"
    {
        return None;
    }
    let words: Vec<String> = leaves_of(tree, *np).into_iter().map(|(t, _)| word_text(words, t)).collect();
    (!words.is_empty()).then_some(words)
}

/// A copular relation noun gives an event only when its noun head and prepositional role are both present in the
/// parse. `Err` means a relation noun was found but this shape is incomplete or unsupported, so the ordinary
/// copular reading must not collapse it to an unrelated occupation.
fn relational_copula(
    tree: &Tree,
    words: &[Word],
    group: &VerbGroup,
    cx: &LanguageContext,
    shape: CopulaShape<'_>,
) -> Result<Option<(Message, Frame)>, ()> {
    let subject_relation = shape.subject.and_then(|n| relation_in_np(tree, words, n));
    let predicate_relation = shape.pred.and_then(|n| relation_in_pred(tree, words, n));
    let (relation, before) = match (subject_relation, predicate_relation) {
        (None, None) => return Ok(None),
        (Some(_), Some(_)) => return Err(()),
        (Some(relation), None) => {
            let Some(wh @ ("who" | "whom")) = shape.question_word else { return Err(()) };
            if shape.kind != "ask" {
                return Err(());
            }
            (relation, vec![wh.to_string()])
        }
        (None, Some(relation)) => {
            if shape.question_word.is_some() && !shape.subject_is_wh {
                return Err(());
            }
            let before = shape.subject.map(|n| leaves_of(tree, n).into_iter().map(|(t, _)| word_text(words, t)).collect()).unwrap_or_default();
            (relation, before)
        }
    };
    let after = relation_complement(tree, words, relation.preposition).ok_or(())?;
    let mut event = group.clone();
    event.lemma = relation.event;
    event.perfect = false;
    event.progressive = false;
    event.passive = false;
    let clause = Clause {
        line: String::new(),
        group: event.clone(),
        question: shape.kind == "ask" || shape.line_asks,
        command: false,
        before,
        after,
    };
    for frame in frame::frames_of(&event) {
        let Some(open) = frame::clause_message_open(&clause, &frame, cx) else { continue };
        let message = if open.act == mcl::Act::AskWh {
            open
        } else if clause.question {
            Message { act: mcl::Act::AskIf, ..open }
        } else {
            open
        };
        if stands(&message, cx) && matches!(message.nodes.first(), Some(Node::Ev { roles, .. })
            if roles.iter().any(|(role, _)| *role == relation.head_role)
                && roles.iter().any(|(role, _)| *role == relation.complement_role)) {
            return Ok(Some((message, frame)));
        }
    }
    Err(())
}

/// The class of a leaf node: its reading in the word's classes, by the index the parse gave, else the first of the
/// same class name.
fn leaf_cls<'a>(words: &'a [Word], tree: &Tree, n: usize) -> Option<&'a Cls> {
    let node = tree.nodes.get(n)?;
    let leaf = node.leaf.as_ref()?;
    let w = &words[leaf.token];
    let by_index = leaf.lex.and_then(|e| super::given(w).get(e).copied()).and_then(|i| w.cls.get(i)).filter(|c| c.class == node.sym);
    by_index.or_else(|| w.cls.iter().find(|c| c.class == node.sym))
}

/// The token of a leaf node.
fn token_of(tree: &Tree, n: usize) -> Option<usize> {
    tree.nodes.get(n)?.leaf.as_ref().map(|l| l.token)
}

/// The line of a construction's `as` field with each `{label}` replaced by the words under that label. A word that
/// is a name, and "I", stay as written; the others are lower case.
pub(in crate::english) fn fill_line(line: &str, tree: &Tree, words: &[Word]) -> Option<String> {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}')? + open;
        out.push_str(&rest[..open]);
        let node = tree.find(&rest[open + 1..close])?;
        let said: Vec<String> = leaves_of(tree, node)
            .into_iter()
            .map(|(t, sym)| if matches!(sym, "NAME" | "SITESTART" | "SITEMIDDLE" | "SITEHEAD") || words[t].orig == "I" {
                words[t].orig.clone()
            } else { words[t].text.clone() })
            .collect();
        out.push_str(&said.join(" "));
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// The roles a question word asks for, by the preposition it is stranded after ("Where did you see me?" has none).
fn asked_roles(strand: Option<&str>, wh: &str) -> Vec<mcl::Role> {
    match strand {
        None => frame::fronted_roles(wh).to_vec(),
        Some("from") => vec![mcl::Role::Source],
        Some("to") => vec![mcl::Role::Goal, mcl::Role::Recipient],
        Some("about") => vec![mcl::Role::Topic],
        Some("at" | "in") => vec![mcl::Role::Place],
        Some("with") => vec![mcl::Role::Instrument],
        Some("for") => vec![mcl::Role::Purpose, mcl::Role::Recipient],
        Some(_) => Vec::new(),
    }
}

/// The question word of a line as the reading's act names it ("who", "whose", "where", "when", "why", else "what").
fn wh_of(words: &[Word]) -> Wh {
    match words.first().map(|w| w.text.as_str()) {
        Some("who" | "whom") => Wh::Who,
        Some("whose") => Wh::Whose,
        Some("where") => Wh::Where,
        Some("when") => Wh::When,
        Some("why") => Wh::Why,
        _ => Wh::What,
    }
}

/// The message with its event as the plain deed asked for: the modal of "Can I buy bread?" is carried by the request itself.
fn without_modal(m: &Message) -> Message {
    let mut out = m.clone();
    if let Some(Node::Ev { attrs, .. }) = out.nodes.first_mut() {
        attrs.modality = mcl::Modality::None;
        attrs.tense = None;
    }
    out.canonical()
}

/// Whether an event is a favour for the speaker: the addressee does it, or the speaker does it and the addressee takes no
/// part in it ("Can I help you?" is an offer, not a request); a negated or an ongoing event asks for no favour.
fn asks_a_favour(m: &Message) -> bool {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return false };
    if attrs.negative || attrs.aspect.is_some() || roles.len() < 2 {
        return false;
    }
    let at = |id: &mcl::NodeId| m.nodes.get(usize::from(id.0));
    let Some(agent) = roles.iter().find(|(r, _)| *r == mcl::Role::Agent).and_then(|(_, id)| at(id)) else { return false };
    match agent {
        Node::En(mcl::Ent::Addressee) => true,
        Node::En(mcl::Ent::Speaker) => !roles.iter().any(|(_, id)| matches!(at(id), Some(Node::En(mcl::Ent::Addressee)))),
        _ => false,
    }
}

/// Whether a message is a candidate: valid, and every concept of it known to the listener.
fn stands(m: &Message, cx: &LanguageContext) -> bool {
    m.validate().is_ok() && frame::message_known(m, cx)
}

/// The meaning of a message that a recipe of another grammar gave (the dialogue's, round R3): a reading with the message,
/// when the listener knows every concept of it; none otherwise.
pub(super) fn of_message(m: Message, words: &[Word], cx: &LanguageContext) -> Option<Meaning> {
    if !stands(&m, cx) {
        return None;
    }
    let no_frame = Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: None };
    Some(Meaning::Reading(reading_of(&m, &no_frame, words), m))
}

/// A checked MCL message as the reading returned by the chart.
fn reading_of(m: &Message, f: &Frame, words: &[Word]) -> Reading {
    if let Some(plan) = speech::plan_of_heard(m) {
        let mut utt = plan.utt;
        if let Some(c) = utt.content.as_mut() {
            super::pronoun::point_back(c, words);
            // "Do you know the time?": the empty "it" of "What time is it?", which the line leaves unsaid
            if utt.act == Act::AskWh(Wh::When) && c.pred == Concept::Be && c.agent == crate::english::Arg::Unknown && c.thing == crate::english::Arg::None {
                c.agent = crate::english::Arg::Third(2);
            }
        }
        return Reading { utt, confidence: 60, certainty: plan.certainty };
    }
    let event = m.nodes.iter().find_map(|n| match n {
        Node::Ev { concept, .. } => adapt::from_legend(*concept),
        _ => None,
    });
    let mut content = Content::new(event.unwrap_or(Concept::Do));
    content.frame = Some(Frame { message: Some(Box::new(m.clone())), ..f.clone() });
    let act = if m.act == mcl::Act::AskWh { Act::AskWh(wh_of(words)) } else { frame::old_act(m.act) };
    Reading {
        utt: Utterance { act, content: Some(content), cue: None },
        confidence: 60,
        certainty: Certainty::Sure,
    }
}

/// The reading of an age question about the speaker or the addressee, which the own-facts reader takes; none for any other
/// subject.
fn age_reading(tree: &Tree, words: &[Word]) -> Option<Reading> {
    let subject = fill_line("{S}", tree, words)?;
    let copula = fill_line("{x}", tree, words)?;
    speech::age_query(&subject.to_ascii_lowercase(), &copula)
}

/// What a parse means, read from its tree and the words of the line.
pub(super) fn of(g: &Grammar, p: &Parse, words: &[Word], text: &str, cx: &LanguageContext) -> Result<Meaning, Fail> {
    of_with_alternatives(g, p, words, text, cx, None)
}

pub(super) fn of_with_alternatives(
    g: &Grammar, p: &Parse, words: &[Word], text: &str, cx: &LanguageContext,
    alternatives: Option<&mut Vec<(Reading, Message)>>,
) -> Result<Meaning, Fail> {
    let tree = &p.tree;
    // The first word of the line the grammar could not place stands for an open class, and the parse says which.
    let unknown = tree.nodes.iter().filter(|n| n.leaf.as_ref().is_some_and(|l| l.unknown)).min_by_key(|n| n.from);
    if let Some(n) = unknown {
        return Err(Fail::Unknown { token: n.from, class: n.sym.clone() });
    }
    let c = &g.constructions()[p.construction];
    // A construction with a recipe (docs/lingua.md 22.22) means what its lines say. NoMatch is a line that is not the
    // recipe's shape: grammatical, no message. A construction that keeps a `means` besides its recipe (`as`, `age`, `none`)
    // is read by the `means` when the recipe is off, does not match, or does not compile. Conflict, Incomplete and Refused
    // read as no meaning for now.
    let kept = !matches!(c.means.trim(), "");
    if !c.semantics.is_empty() {
        // `age` keeps its own reader for the speaker and the addressee, whose years the own-facts reader takes; the recipe of
        // `how-old` reads the other subjects (a named person) without the rewritten line.
        let own = c.means.trim() == "age" && age_reading(tree, words).is_some();
        match &*bind::recipe(c) {
            Err(_) if !kept => return Err(Fail::NoMeaning),
            Ok(Some(recipe)) if (bind::native() || !kept) && !own => {
                let no_frame = Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: None };
                let told = |m: Message| Meaning::Reading(reading_of(&m, &no_frame, words), m);
                if !bind::native() {
                    return Ok(bind::legacy_lack(tree, words).map_or(Meaning::Nothing, told));
                }
                match bind::lower(recipe, tree, words) {
                    bind::Lowered::Meaning(m) => return Ok(told(m)),
                    bind::Lowered::NoMatch if !kept => return Ok(Meaning::Nothing),
                    _ if !kept => return Err(Fail::NoMeaning),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let means = c.means.trim();
    if means == "age" {
        // The own-facts reader represents age as an unknown number of years.
        // Preserve the actual subject, even when the town cannot supply its age.
        let subject = fill_line("{S}", tree, words).ok_or(Fail::NoMeaning)?;
        let copula = fill_line("{x}", tree, words);
        if let Some(reading) = age_reading(tree, words) {
            let (message, _) = speech::heard(&reading);
            return Ok(Meaning::Reading(reading, message));
        }
        let aux = match copula.as_deref() {
            Some("is") => "does",
            Some("am" | "are") => "do",
            Some("was" | "were") => "did",
            _ => return Ok(Meaning::Nothing),
        };
        return Ok(Meaning::Line(format!("How many years {aux} {subject} have?")));
    }
    if means == "none" {
        return Ok(Meaning::Nothing);
    }
    if let Some(line) = means.strip_prefix("as ") {
        return fill_line(line, tree, words).map(Meaning::Line).ok_or(Fail::NoMeaning);
    }
    let kind = means.strip_prefix("clause ").map(str::trim).ok_or(Fail::NoMeaning)?;

    let kid = |label: &str| tree.kid(0, label);
    let (x, l, s, w, strand, neg) = (kid("x"), kid("L"), kid("S"), kid("w"), kid("strand"), kid("neg"));
    let l_cls = l.and_then(|n| leaf_cls(words, tree, n));
    if l.is_some() && l_cls.is_none() {
        return Err(Fail::NoMeaning);
    }
    // The lemma is the verb's; with no verb the clause is "be", and the auxiliary must be the copula.
    let lemma: &'static str = match (l_cls, x) {
        (Some(cls), _) => cls.lemma.ok_or(Fail::NoMeaning)?,
        (None, Some(xn)) if tree.nodes[xn].sym == "COP" => "be",
        _ => return Err(Fail::NoMeaning),
    };
    let xw = x.and_then(|n| token_of(tree, n)).map(|t| words[t].text.as_str()).unwrap_or("");
    let xc = x.map(|n| tree.nodes[n].sym.as_str()).unwrap_or("");
    let past_l = l_cls.is_some_and(|c| c.feats.contains(&"past"));
    let tense = if matches!(xw, "did" | "was" | "were" | "had") || (x.is_none() && past_l) {
        PTense::Past
    } else if matches!(xw, "will" | "shall") {
        PTense::Future
    } else {
        PTense::Present
    };
    let modal = match xw {
        "can" => Some(Modal::Can),
        "could" => Some(Modal::Could),
        "may" => Some(Modal::May),
        "might" => Some(Modal::Might),
        "must" => Some(Modal::Must),
        "should" => Some(Modal::Should),
        "would" => Some(Modal::Would),
        _ => None,
    };
    let group = VerbGroup {
        lemma,
        tense,
        perfect: xc == "HAVE" && l.is_some(),
        progressive: xc == "COP" && l_cls.is_some_and(|c| c.feats.contains(&"ing")),
        passive: xc == "COP" && l_cls.is_some_and(|c| c.feats.contains(&"part")),
        modal,
        negative: neg.is_some(),
    };

    let subject_words: Vec<String> = s.map(|n| leaves_of(tree, n).into_iter().map(|(t, _)| word_text(words, t)).collect()).unwrap_or_default();
    let before: Vec<String> = if kind == "order" { vec!["you".to_string()] } else { subject_words.clone() };
    // The words of every other kid of the root, in order; the end of the line and "please" are left out.
    let mut after: Vec<String> = Vec::new();
    for &k in &tree.nodes[0].kids {
        let labelled = tree.nodes[k].label.as_deref().is_some_and(|l| matches!(l, "w" | "x" | "neg" | "S" | "L" | "strand" | "o"));
        if labelled {
            continue;
        }
        for (t, sym) in leaves_of(tree, k) {
            if !matches!(sym, "END" | "PLEASE") {
                after.push(word_text(words, t));
            }
        }
    }

    let line_asks = text.ends_with('?');
    let question_word: Option<String> = w.and_then(|n| token_of(tree, n)).map(|t| words[t].text.clone());
    let strand_word: Option<String> = strand.and_then(|n| token_of(tree, n)).map(|t| words[t].text.clone());
    let subject_is_wh = s.is_some_and(|n| tree.nodes[n].sym == "WH");
    let clause = |before: Vec<String>, after: Vec<String>| Clause {
        line: text.to_string(),
        group: group.clone(),
        question: kind == "ask" || line_asks,
        command: kind == "order",
        before,
        after,
    };

    // A relational noun such as "owner" names an event role. Read it only when the parsed copula clause supplies
    // both the noun's role and its selected prepositional role.
    if lemma == "be" && xc == "COP" {
        match relational_copula(
            tree,
            words,
            &group,
            cx,
            CopulaShape {
                subject: s,
                pred: kid("P"),
                question_word: question_word.as_deref(),
                subject_is_wh,
                kind,
                line_asks,
            },
        ) {
            Ok(Some((m, f))) => return Ok(Meaning::Reading(reading_of(&m, &f, words), m)),
            Ok(None) => {}
            Err(()) => return Err(Fail::NoMeaning),
        }
    }

    let mut cands: Vec<(Message, Frame)> = Vec::new();
    let mut need: Option<&'static str> = None;
    for f in frame::frames_of(&group) {
        // "Who is the baker?": the question word is the subject and the rest its complement.
        if kind == "ask" && lemma == "be" && !subject_is_wh {
            if let Some(wh) = question_word.as_deref().filter(|q| matches!(*q, "who" | "what")) {
                let mut rest = subject_words.clone();
                rest.extend(after.iter().cloned());
                if let Some(m) = frame::clause_message_open(&clause(vec![wh.to_string()], rest), &f, cx) {
                    if stands(&m, cx) {
                        cands.push((m, f.clone()));
                    }
                }
            }
        }
        let Some(open) = frame::clause_message_open(&clause(before.clone(), after.clone()), &f, cx) else {
            continue;
        };
        if let Err(mcl::Invalid::NeedsRole(_, word)) = (Message { act: mcl::Act::AskIf, ..open.clone() }).validate() {
            need.get_or_insert(word);
        }
        let mut options: Vec<Message> = Vec::new();
        if kind == "ask" {
            if let Some(wh) = question_word.as_deref() {
                for role in asked_roles(strand_word.as_deref(), wh) {
                    options.extend(frame::with_asked(&open, role));
                }
            } else if subject_is_wh {
                options.push(open.clone());
            } else {
                // A modal question of what the addressee does for the speaker, or what the speaker may do for themself, is
                // asked as a request when the composer words the request as the line, or words neither act as it (a noun
                // it says in other words: "a loaf", "it").
                let favour = Message { act: mcl::Act::Request, ..open.clone() };
                let ask = Message { act: mcl::Act::AskIf, ..open.clone() };
                let asked = group.modal.is_some() && asks_a_favour(&favour) && stands(&favour, cx);
                let worded = [favour.clone(), without_modal(&favour)].into_iter().find(|f| asked && frame::worded_as(f, text));
                let unworded = asked && !frame::worded_as(&ask, text);
                options.push(worded.or(unworded.then_some(favour)).unwrap_or(ask));
            }
        } else if kind == "order" {
            options.push(Message { act: mcl::Act::Request, ..open.clone() });
        } else if line_asks {
            options.push(Message { act: mcl::Act::AskIf, ..open.clone() });
        } else {
            // A statement of the speaker's own deed in the future or with "can" promises or offers it (docs/lingua.md 22.14).
            let up = frame::takes_up(&open).map(|act| Message { act, ..open.clone() }).filter(|m| m.validate().is_ok());
            options.push(up.unwrap_or_else(|| open.clone()));
        }
        // A question with a question word asks for a role: a word the builder took for something else ("How is the
        // harvest?" with "How" as a name) gives no question and is left unread.
        let wh_question = kind == "ask" && (question_word.is_some() || subject_is_wh);
        for m in options {
            if stands(&m, cx) && (!wh_question || m.act == mcl::Act::AskWh) {
                cands.push((m, f.clone()));
            }
        }
    }

    // The caller that collects the ties (`alternatives`) gets them as before; the callers that take one reading get a conflict.
    let chosen = match choose(&cands, text, bind::native() && alternatives.is_none()) {
        Choice::One(i) => cands.get(i),
        Choice::Conflict => {
            return Err(Fail::Conflict(cands.iter().map(|(m, f)| (reading_of(m, f, words), m.clone())).collect()));
        }
        Choice::Nothing => None,
    };
    let Some((m, f)) = chosen else {
        return Err(match need {
            Some(need) => {
                // A strand ("Have we met before?") is words after the verb too: the line does not end without its object.
                let bare = match after.as_slice() {
                    [] if strand.is_none() => Bare::Nothing,
                    [one] if matches!(one.as_str(), "me" | "us" | "him" | "her" | "them") => Bare::Recipient,
                    _ => Bare::No,
                };
                // The clause builder takes a lone "me" for the thing given; what is missing is then the thing.
                let need = if bare == Bare::Recipient && need == "recipient" { "theme" } else { need };
                Fail::Needs { verb: lemma, need, bare, obj: l_cls.is_some_and(|c| c.feats.contains(&"obj")) }
            }
            None => Fail::NoMeaning,
        });
    };
    if let Some(alternatives) = alternatives {
        let matches_surface = frame::worded_as(m, text);
        alternatives.extend(cands.iter().filter(|(other, _)| {
            other != m && (!matches_surface || frame::worded_as(other, text))
        }).map(|(other, frame)| (reading_of(other, frame, words), other.clone())));
    }
    Ok(Meaning::Reading(reading_of(m, f, words), m.clone()))
}

/// The slips of a line that is read: an agreement of the subject with the verb (the span of the verb, and the words
/// that would be right), and a verb form of a regular past of an irregular verb.
pub(super) fn slips(g: &Grammar, p: &Parse, words: &[Word], m: &Message) -> Vec<Slip> {
    let tree = &p.tree;
    let better = speech::said_back(m).unwrap_or_default();
    let mut out = Vec::new();
    // The agreements are `agree` fields of the construction; the slip falls on the verb, the right-hand slot.
    let agreements = g.constructions()[p.construction].agreements();
    for i in grammar::broken(g, p, &super::tokens(g, words)) {
        let node = agreements[i].right_nodes(tree).first().copied();
        if let Some(t) = node.and_then(|n| token_of(tree, n)) {
            out.push(Slip { kind: SlipKind::Agreement, span: words[t].span, better: better.clone() });
        }
    }
    for i in tree.leaves(0) {
        if leaf_cls(words, tree, i).is_some_and(|c| c.penalty == 3) {
            if let Some(t) = token_of(tree, i) {
                out.push(Slip { kind: SlipKind::VerbForm, span: words[t].span, better: better.clone() });
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "meaning_tests.rs"]
mod tests;
