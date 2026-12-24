//! The older clause reader, which reads the `means` of a row: the words of the clause go to the frame reader as a plain line. The recipe
//! of a row is asked first (meaning.rs); this reads what the general clause (bind_clause.rs) does not hold yet, and names what a line
//! cut short lacks. docs/lingua.md 22.25 says what is left to it. Nothing new is added here.

use super::acts::{about_the_named, asks_a_favour, completed, likeliest, taken_up, told_name, without_modal};
use super::bind;
use super::classes::Word;
use super::meaning::{choose, fill_line, leaf_cls, leaves_of, reading_of, stands, token_of, word_text, Bare, Choice, Fail, Meaning};
use super::relation::{relational_copula, CopulaShape};
use crate::english::frame::Clause;
use crate::english::plan::{Modal, Tense as PTense, VerbGroup};
use crate::english::{frame, speech, Frame, LanguageContext, Reading};
use crate::mcl::{self, Message};
use grammar::Tree;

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

/// The reading of an age question about the speaker or the addressee, which the own-facts reader takes; none for any other
/// subject.
pub(super) fn age_reading(tree: &Tree, words: &[Word]) -> Option<Reading> {
    let subject = fill_line("{S}", tree, words)?;
    let copula = fill_line("{x}", tree, words)?;
    speech::age_query(&subject.to_ascii_lowercase(), &copula)
}

/// What the `means` of a row says of the tree.
pub(super) fn read(
    means: &str, tree: &Tree, words: &[Word], text: &str, cx: &LanguageContext,
    alternatives: Option<&mut Vec<(Reading, Message)>>,
) -> Result<Meaning, Fail> {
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
            let light = matches!(sym, "ADV" | "TIME") && (bind::LIGHT.contains(&words[t].text.as_str()) || words[t].text == "now");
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
                let own_day = super::acts::own_day(&open);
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
            options.push(taken_up(&open, xw, &subject_words).unwrap_or_else(|| told_name(open.clone())));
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
