//! What a parse means (docs/lingua.md 20.7): the clause of a construction, built by the present clause builder
//! from the words of its slots; the line a construction stands for; or nothing. The slips of a line that is read
//! all the same are named here too.

use super::acts::{bare_act, counted_coins};
use super::bind;
use super::classes::{marked, Cls, Word};
use super::verdict::{Slip, SlipKind};
use crate::english::{adapt, frame, speech, Act, Certainty, Concept, Content, Frame, LanguageContext, Link, Reading, Utterance, Wh};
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
pub(super) fn word_text(words: &[Word], i: usize) -> String {
    let w = &words[i];
    if w.cap || (i == 0 && frame::is_name(&w.orig)) {
        w.orig.clone()
    } else {
        w.text.clone()
    }
}

/// The leaves under node `of` in order: each token with the class (or literal) of the leaf.
pub(super) fn leaves_of(tree: &Tree, of: usize) -> Vec<(usize, &str)> {
    tree.leaves(of)
        .into_iter()
        .filter_map(|i| tree.nodes[i].leaf.as_ref().map(|l| (l.token, tree.nodes[i].sym.as_str())))
        .collect()
}

/// The class of a leaf node: its reading in the word's classes, by the index the parse gave, else the first of the
/// same class name.
pub(super) fn leaf_cls<'a>(words: &'a [Word], tree: &Tree, n: usize) -> Option<&'a Cls> {
    let node = tree.nodes.get(n)?;
    let leaf = node.leaf.as_ref()?;
    let w = &words[leaf.token];
    let by_index = leaf.lex.and_then(|e| super::given(w).get(e).copied()).and_then(|i| w.cls.get(i)).filter(|c| c.class == node.sym);
    by_index.or_else(|| w.cls.iter().find(|c| c.class == node.sym))
}

/// The token of a leaf node.
pub(super) fn token_of(tree: &Tree, n: usize) -> Option<usize> {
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

/// The question word of a line as the reading's act names it ("who", "whose", "where", "when", "why", else "what").
fn wh_of(words: &[Word]) -> Wh {
    let asks = [("agent", Wh::Who), ("patient", Wh::Who), ("owner", Wh::Whose), ("place", Wh::Where), ("time", Wh::When), ("cause", Wh::Why)];
    let said = words.first().and_then(|w| asks.into_iter().find(|(feature, _)| marked(w, "WH", feature)));
    said.map_or(Wh::What, |(_, wh)| wh)
}

/// Whether a message is a candidate: valid, and every concept of it known to the listener.
pub(super) fn stands(m: &Message, cx: &LanguageContext) -> bool {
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
pub(super) fn reading_of(m: &Message, f: &Frame, words: &[Word]) -> Reading {
    let mut reading = plain_reading(m, f, words);
    // the plan of a conditional is the plan of its main clause, linked to that of its condition
    if let (Some(mcl::Node::Op { op: op @ mcl::Op::If(_), args }), Some(content)) = (m.nodes.first(), reading.utt.content.as_mut()) {
        let mut condition = Message { act: mcl::Act::Assert, ..m.clone() };
        condition.nodes[0] = m.nodes[usize::from(args[0].0)].clone();
        let supposed = speech::plan_of_heard(&condition.canonical()).and_then(|p| p.utt.content);
        content.link = content.link.take().or(supposed.map(|c| Box::new(Link { op: *op, others: vec![c], holder: crate::english::Arg::None })));
    }
    reading
}

fn plain_reading(m: &Message, f: &Frame, words: &[Word]) -> Reading {
    let will_you = words.len() > 2 && marked(&words[0], "MOD", "fut") && marked(&words[1], "PRON", "addressee");
    let foreseen = will_you.then(|| super::acts::foreseen(m)).flatten();
    let m = foreseen.as_ref().unwrap_or(m);
    if let Some(plan) = speech::plan_of_heard(m) {
        let mut utt = plan.utt;
        if let Some(c) = utt.content.as_mut() {
            super::pronoun::point_back(c, words, matches!(utt.act, Act::AskIf | Act::AskWh(_)));
            // "Do you know the time?": the empty "it" of "What time is it?", which the line leaves unsaid
            if utt.act == Act::AskWh(Wh::When) && c.pred == Concept::Be && c.agent == crate::english::Arg::Unknown && c.thing == crate::english::Arg::None {
                c.agent = crate::english::Arg::Third(2);
            }
        }
        // "Can you repair my axe?": an ability the plan has no word for is asked after, never told
        if utt.act == Act::Assert && m.act == mcl::Act::Request && words.last().is_some_and(|w| w.text == "?") {
            utt.act = Act::AskIf;
        }
        utt.act = bare_act(m).unwrap_or(utt.act);
        // "Who was hurt?": the asked one of the message is a person, which only the question word says
        if matches!(utt.act, Act::AskWh(_)) && wh_of(words) == Wh::Who {
            utt.act = Act::AskWh(Wh::Who);
        }
        // "What is at the board?": the line asks with "what", which the message's asked one does not keep
        if matches!(utt.act, Act::AskWh(_)) && words.first().is_some_and(|w| marked(w, "WH", "theme")) {
            if let Some(c) = utt.content.as_mut().filter(|c| c.pred == Concept::Be && c.agent == crate::english::Arg::Asked && c.thing == crate::english::Arg::None && c.place != crate::english::Arg::None) {
                // the message does not keep "what", so this one is worded from the plan
                c.frame = None;
                utt.act = Act::AskWh(Wh::What);
            }
        }
        // an offer or a proposal put as a question ("Shall I sell you two loaves?") is still the offer the message says
        if matches!(m.act, mcl::Act::Offer | mcl::Act::Propose) && matches!(utt.act, Act::Assert | Act::AskIf) {
            utt.act = frame::old_act(m.act);
        }
        return Reading { utt, confidence: 60, certainty: plan.certainty };
    }
    let (pred, negative) = m.nodes.iter().find_map(|n| match n {
        Node::Ev { concept, attrs, .. } => adapt::from_legend(*concept).map(|p| (p, attrs.negative)),
        _ => None,
    }).unwrap_or((Concept::Do, false));
    let mut content = Content::new(pred);
    // The compatibility plan names only one event of a contrast. It must
    // keep the polarity of that same event even when And reordered it.
    if matches!(m.nodes.first(), Some(Node::Op { op: mcl::Op::And, .. })) && words.iter().any(|w| w.text == "but") {
        content.neg = negative;
    }
    content.frame = Some(Frame { message: Some(Box::new(m.clone())), ..f.clone() });
    let act = if m.act == mcl::Act::AskWh { Act::AskWh(wh_of(words)) } else { bare_act(m).unwrap_or_else(|| frame::old_act(m.act)) };
    Reading {
        utt: Utterance { act, content: Some(content), cue: None },
        confidence: 60,
        certainty: Certainty::Sure,
    }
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
    if super::tables::states_rather_than_is_done(&c.name, tree, words) {
        return Err(Fail::NoMeaning);
    }
    let kept = !matches!(c.means.trim(), "");
    if !c.semantics.is_empty() {
        // `age` keeps its own reader for the speaker and the addressee, whose years the own-facts reader takes; the recipe of
        // `how-old` reads the other subjects (a named person) without the rewritten line.
        let own = c.means.trim() == "age" && super::means::age_reading(tree, words).is_some();
        match &*bind::recipe(c) {
            Err(_) if !kept => return Err(Fail::NoMeaning),
            Ok(Some(recipe)) if (bind::native() || !kept) && !own => {
                let no_frame = Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: None };
                let told = |mut m: Message| {
                    counted_coins(&mut m);
                    Meaning::Reading(reading_of(&m, &no_frame, words), m)
                };
                if !bind::native() {
                    return Ok(bind::legacy_lack(tree, words).map_or(Meaning::Nothing, told));
                }
                match super::by_recipe::message(recipe, tree, words, cx) {
                    bind::Lowered::Meaning(m) => return Ok(told(m)),
                    bind::Lowered::NoMatch if !kept => return Ok(Meaning::Nothing),
                    _ if !kept => return Err(Fail::NoMeaning),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    super::means::read(c.means.trim(), tree, words, text, cx, alternatives)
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
