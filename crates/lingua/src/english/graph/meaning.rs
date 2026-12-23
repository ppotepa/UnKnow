//! What a parse means (docs/lingua.md 20.7): the clause of a construction, built by the present clause builder
//! from the words of its slots; the line a construction stands for; or nothing. The slips of a line that is read
//! all the same are named here too.

use super::acts::{about_the_named, asks_a_favour, completed, counted_coins, likeliest, offered, promised, refused, told_name, without_modal};
use super::bind;
use super::classes::{Cls, Word};
use super::relation::{relational_copula, CopulaShape};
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

/// The force of an act with no deed of its own, which would else be told as a statement: an acceptance, a refusal,
/// and "Never mind.", which the older readers hear as an exclamation.
fn bare_act(m: &Message) -> Option<Act> {
    let [Node::En(_)] = m.nodes.as_slice() else { return None };
    match m.act {
        mcl::Act::Accept => Some(Act::Accept),
        mcl::Act::Refuse | mcl::Act::Deny => Some(Act::Refuse),
        mcl::Act::Cancel => Some(Act::Exclaim),
        _ => None,
    }
}

/// A checked MCL message as the reading returned by the chart.
fn reading_of(m: &Message, f: &Frame, words: &[Word]) -> Reading {
    let will_you = words.len() > 2 && words[0].text.eq_ignore_ascii_case("will") && words[1].text.eq_ignore_ascii_case("you");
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
        // "What is at the board?": the line asks with "what", which the message's asked one does not keep
        if matches!(utt.act, Act::AskWh(_)) && words.first().is_some_and(|w| w.text == "what") {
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
    let event = m.nodes.iter().find_map(|n| match n {
        Node::Ev { concept, .. } => adapt::from_legend(*concept),
        _ => None,
    });
    let mut content = Content::new(event.unwrap_or(Concept::Do));
    content.frame = Some(Frame { message: Some(Box::new(m.clone())), ..f.clone() });
    let act = if m.act == mcl::Act::AskWh { Act::AskWh(wh_of(words)) } else { bare_act(m).unwrap_or_else(|| frame::old_act(m.act)) };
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
    if super::tables::states_rather_than_is_done(&c.name, tree, words) {
        return Err(Fail::NoMeaning);
    }
    let kept = !matches!(c.means.trim(), "");
    if !c.semantics.is_empty() {
        // `age` keeps its own reader for the speaker and the addressee, whose years the own-facts reader takes; the recipe of
        // `how-old` reads the other subjects (a named person) without the rewritten line.
        let own = c.means.trim() == "age" && age_reading(tree, words).is_some();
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
                match bind::lower(recipe, tree, words) {
                    bind::Lowered::Meaning(m) => return Ok(told(super::tables::tidied(m, words))),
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
    // `Aux:x` is a rule over one word ("did", "will"): the word is what the clause asks for
    let x = x.map(|n| match tree.leaves(n).as_slice() {
        [leaf] => *leaf,
        _ => n,
    });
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
    // "I couldn't come.": what one was not able to do lies behind; "could" alone is a chance ("It could rain."), and a question
    // with it a polite one.
    let unable = xw == "could" && neg.is_some() && kind == "tell";
    let tense = if matches!(xw, "did" | "was" | "were" | "had") || unable || (x.is_none() && past_l) {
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
    let before: Vec<String> = match kind {
        "order" => vec!["you".to_string()],
        "lets" => vec!["we".to_string()],
        _ => subject_words.clone(),
    };
    // The words of every other kid of the root, in order; the end of the line and "please" are left out. What stands before the
    // subject ("Tomorrow I'll bring the wood.") is said as after the verb.
    let mut after: Vec<String> = Vec::new();
    let mut fronted: Vec<String> = Vec::new();
    let of_amount = kind == "amount";
    for &k in &tree.nodes[0].kids {
        let labelled = tree.nodes[k].label.as_deref().is_some_and(|l| matches!(l, "w" | "x" | "neg" | "S" | "L" | "L2" | "strand" | "o"));
        // the "to" of "want to" and the "let us" before a deed are no words of it
        let lead: &[&str] = match kind { "wish" => &["to"], "lets" => &["let", "us", "'s"], _ => &[] };
        let mark = tree.nodes[k].leaf.as_ref().is_some_and(|l| lead.contains(&words[l.token].text.as_str()) && l.lex.is_none());
        let counted = of_amount && tree.nodes[k].label.as_deref() == Some("o");
        if mark || labelled && !counted {
            continue;
        }
        for (t, sym) in leaves_of(tree, k) {
            // "just", "still" and "now" say when or how lately, which the tense of the clause says already
            let light = matches!(sym, "ADV" | "TIME") && matches!(words[t].text.as_str(), "just" | "still" | "also" | "already" | "honestly" | "too" | "now");
            if !matches!(sym, "END" | "PLEASE") && !light && !(of_amount && words[t].text == "how" || sym == "QUANT") {
                let ahead = kind == "tell" && s.is_some_and(|s| tree.nodes[k].from < tree.nodes[s].from);
                if ahead { &mut fronted } else { &mut after }.push(word_text(words, t));
            }
        }
    }
    after.extend(fronted);

    let line_asks = text.ends_with('?');
    let question_word: Option<String> = w.and_then(|n| token_of(tree, n)).map(|t| words[t].text.clone());
    let strand_word: Option<String> = strand.and_then(|n| token_of(tree, n)).map(|t| words[t].text.clone());
    let subject_is_wh = s.is_some_and(|n| tree.nodes[n].sym == "WH");
    let clause = |before: Vec<String>, after: Vec<String>| Clause {
        line: text.to_string(),
        group: group.clone(),
        question: matches!(kind, "ask" | "amount") || line_asks,
        command: kind == "order",
        before,
        after,
    };

    if kind == "wish" {
        let of = kid("o").map(|n| leaves_of(tree, n).into_iter().map(|(t, _)| word_text(words, t)).collect()).unwrap_or_default();
        let deed = kid("L2").and_then(|n| leaf_cls(words, tree, n)).and_then(|c| c.lemma).ok_or(Fail::NoMeaning)?;
        let w = super::wish::Wish {
            line: text, verb: lemma, deed, holder: subject_words, of, after,
            negative: neg.is_some(), modal: (!xw.is_empty()).then_some(xw), asks: line_asks,
        };
        let m = super::wish::message(&w, cx).filter(|m| stands(m, cx)).ok_or(Fail::NoMeaning)?;
        let no_frame = Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: None };
        return Ok(Meaning::Reading(reading_of(&m, &no_frame, words), m));
    }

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
                        cands.push((about_the_named(m), f.clone()));
                    }
                }
            }
        }
        // "Open the shop for me.": a favour is for the one who asks it, which the event itself does not say
        let favour = matches!(after.as_slice(), [_, .., p, me] if p == "for" && me == "me") && (kind == "order" || group.modal.is_some());
        let open = frame::clause_message_open(&clause(before.clone(), after.clone()), &f, cx)
            .or_else(|| favour.then(|| frame::clause_message_open(&clause(before.clone(), after[..after.len() - 2].to_vec()), &f, cx)).flatten());
        let Some(open) = open else {
            continue;
        };
        if let Err(mcl::Invalid::NeedsRole(_, word)) = (Message { act: mcl::Act::AskIf, ..open.clone() }).validate() {
            need.get_or_insert(word);
        }
        // a question with a question word, or with "do" or "have", leaves its topic to the talk; "Can you tell me" is cut short
        let mut open = completed(super::tidy::tidy(open), of_amount || kind == "ask" && (question_word.is_some() || subject_is_wh || xc != "MOD"));
        super::acts::made_for(&mut open);
        super::pronoun::own_holder(&mut open, &after);
        let mut options: Vec<Message> = Vec::new();
        if of_amount {
            options.extend(super::acts::sum_of(&open).and_then(|m| frame::with_asked(&m, mcl::Role::Amount)).filter(|m| stands(m, cx)));
        } else if kind == "ask" {
            if let Some(wh) = question_word.as_deref() {
                // one role is asked: the likeliest that the verb takes and the line leaves open
                options.extend(likeliest(&open, asked_roles(strand_word.as_deref(), wh)).into_iter().find_map(|role| {
                    frame::with_asked(&open, role).filter(|m| stands(m, cx))
                }));
            } else if subject_is_wh {
                options.push(open.clone());
            } else {
                // A modal question of what the addressee does for the speaker, or what the speaker may do for themself, is
                // asked as a request when the composer words the request as the line, or words neither act as it (a noun
                // it says in other words: "a loaf", "it").
                let favour = Message { act: mcl::Act::Request, ..open.clone() };
                let ask = Message { act: mcl::Act::AskIf, ..open.clone() };
                // "Will you bring bread?" asks a favour as "Can you" does.
                // "Will you work tomorrow?" asks what the other one's own day holds.
                let own_day = matches!(open.nodes.first(), Some(Node::Ev { concept, roles, .. }) if mcl::legend::name_of(*concept) == "Labour" && roles.iter().all(|(r, _)| matches!(r, mcl::Role::Agent | mcl::Role::Time | mcl::Role::Place)));
                let will_you = xw == "will" && subject_words.len() == 1 && subject_words[0].eq_ignore_ascii_case("you") && !own_day;
                let asked = (group.modal.is_some() || will_you) && asks_a_favour(&favour) && stands(&favour, cx);
                let worded = [favour.clone(), without_modal(&favour)].into_iter().find(|f| asked && frame::worded_as(f, text));
                let unworded = asked && (will_you || !frame::worded_as(&ask, text));
                // "Shall we build a road?" puts the deed forward.
                let we = subject_words.len() == 1 && subject_words[0].eq_ignore_ascii_case("we");
                let shared = Message { act: mcl::Act::Propose, ..open.clone() };
                let proposed = (matches!(xw, "shall" | "should") && we && stands(&shared, cx)).then_some(shared);
                // "Shall I sell you bread?": a deed for the one addressed that the speaker asks to do is offered.
                let offered_to = Message { act: mcl::Act::Offer, ..open.clone() };
                let asks_leave = xw == "shall" && subject_words.len() == 1 && subject_words[0].eq_ignore_ascii_case("i");
                let offering = (asks_leave && super::acts::a_service(&open) && stands(&offered_to, cx)).then_some(offered_to);
                options.push(offering.or(proposed).or(worded).or(unworded.then_some(favour)).unwrap_or(ask));
            }
        } else if kind == "lets" {
            options.push(without_modal(&Message { act: mcl::Act::Propose, ..open.clone() }));
        } else if kind == "order" {
            options.push(Message { act: mcl::Act::Request, ..open.clone() });
        } else if line_asks {
            options.push(Message { act: mcl::Act::AskIf, ..open.clone() });
        } else {
            // A statement of the speaker's own deed in the future or with "can" promises or offers it (docs/lingua.md 22.14).
            let act = if matches!(group.modal, Some(Modal::Should | Modal::Could)) && !group.negative && subject_words.len() == 1 && subject_words[0].eq_ignore_ascii_case("we") {
                Some(mcl::Act::Propose)
            } else {
                // "I can bring wood tomorrow.": the day set makes the offer a promise
                promised(&open).filter(|act| *act == mcl::Act::Promise).or_else(|| frame::takes_up(&open).map(|act| offered(act, &open))).or_else(|| promised(&open))
            };
            let up = act.map(|act| Message { act, ..open.clone() }).or_else(|| refused(&open)).filter(|m| m.validate().is_ok());
            options.push(up.unwrap_or_else(|| told_name(open.clone())));
        }
        // A question with a question word asks for a role: a word the builder took for something else ("How is the
        // harvest?" with "How" as a name) gives no question and is left unread.
        let wh_question = of_amount || kind == "ask" && (question_word.is_some() || subject_is_wh);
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
        }).map(|(other, frame)| {
            let other = super::tables::tidied(other.clone(), words);
            (reading_of(&other, frame, words), other)
        }));
    }
    let said = super::tables::tidied(m.clone(), words);
    Ok(Meaning::Reading(reading_of(&said, f, words), said))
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
