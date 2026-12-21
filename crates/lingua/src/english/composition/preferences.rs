//! The preferences, local and goods questions and direct words of a composition.

use super::children::LocalForm;
use super::*;

pub(super) fn polar_preferences(tree: &Tree, words: &[Word], node: usize, text: &str) -> Option<Result<Vec<super::super::Reading>, ()>> {
    tree.kid(node, "polar")?;
    let subject = &tree.nodes[tree.kid(node, "subject")?];
    let verb = &tree.nodes[tree.kid(node, "verb")?];
    let end = tree.nodes[node].to;
    if subject.to != verb.from || words[verb.from].text != "like" {
        return None;
    }
    let clause = text.get(words[subject.from].span.0..words[end - 1].span.1)?;
    Some(graph::child_readings(clause, &super::super::LanguageContext::everything())
        .ok_or(())
        .and_then(|readings| {
            let projected: Vec<_> = readings.iter().filter_map(preference_reading).collect();
            if projected.is_empty() || projected.len() == readings.len() { Ok(projected) } else { Err(()) }
        }))
}

pub(super) fn preference_reading(reading: &super::super::Reading) -> Option<super::super::Reading> {
    use crate::mcl::{Act, Ent, Node, Role};

    let (mut message, lost) = super::super::speech::heard(reading);
    let [Node::Ev { concept, roles, .. }, ..] = message.nodes.as_slice() else { return None };
    if message.act != Act::Assert || *concept != super::super::Concept::Like.mcl() || !lost.0.is_empty() {
        return None;
    }
    let role = |wanted| roles.iter().find(|(role, _)| *role == wanted)
        .and_then(|(_, id)| message.nodes.get(usize::from(id.0)));
    if !matches!(role(Role::Agent), Some(Node::En(Ent::Addressee)))
        || !matches!(role(Role::Patient), Some(Node::En(Ent::Desc { .. })))
    {
        return None;
    }
    message.act = Act::AskIf;
    super::super::speech::plain_direct_question(&message.canonical(), reading.confidence)?
        .analysis.readings.into_iter().next()
}

pub(super) fn preferred_forms(candidates: Option<Vec<dialogue::Candidate>>, supports: impl Fn(&dialogue::Form) -> bool) -> Option<Result<Vec<LocalForm>, ()>> {
    let Some(candidates) = candidates else { return Some(Err(())); };
    let penalty = candidates.first()?.parse.penalty;
    let mut forms = Vec::new();
    let mut unsupported = false;
    for candidate in candidates.into_iter().take_while(|candidate| candidate.parse.penalty == penalty) {
        if !supports(&candidate.form) {
            unsupported = true;
            continue;
        }
        if !forms.iter().any(|(_, form)| form == &candidate.form) {
            forms.push((candidate.name().to_owned(), candidate.form));
        }
    }
    if forms.is_empty() { None } else if unsupported { Some(Err(())) } else { Some(Ok(forms)) }
}

pub(super) fn contextual_site(form: &dialogue::Form) -> bool {
    use dialogue::{Form, Route};
    match form {
        Form::SiteHours(_) => true,
        Form::Route { query, destination: None } => *query != Route::Continue,
        _ => false,
    }
}

pub(super) fn modal_exchange(modal: &str, subject: &str, verb: Option<&Word>) -> bool {
    matches!(modal, "can" | "could" | "may") && subject == "i"
        && verb.is_some_and(|word| matches!(word.text.as_str(), "borrow" | "use" | "pay"))
}

pub(super) fn local_questions(tree: &Tree, words: &[Word], node: usize) -> Option<Result<Vec<LocalForm>, ()>> {
    use dialogue::{Form, Goods, Payment, Route, Work};
    let child = |role| tree.kid(node, role).map(|id| &tree.nodes[id]);
    let n = &tree.nodes[node];
    let head = words[n.from].text.as_str();
    let next = words[n.from + 1].text.as_str();
    let (legacy_site, mut clause): (bool, Vec<Word>) = match (head, next, child("head"), child("polar")) {
        ("where" | "is", _, Some(_), _) | ("how", "far" | "long", Some(_), _)
        | ("which", "way", Some(_), _) | ("when", "does", Some(_), _) =>
            (matches!(head, "where" | "is"), words[n.from..n.to].to_vec()),
        ("what", "time", Some(_), _) if words[n.from..n.to].get(2).is_some_and(|word| word.text == "does") =>
            (false, words[n.from..n.to].to_vec()),
        (_, _, Some(_), _) if modal_exchange(head, next, words[n.from..n.to].get(2)) =>
            (false, words[n.from..n.to].to_vec()),
        ("where", _, None, _) | ("how", "far", None, _) => {
            let (front, subject, aux) = (child("front")?, child("subject")?, child("aux")?);
            (head == "where", words[front.from..front.to].iter().chain(&words[aux.from..aux.to])
                .chain(&words[subject.from..subject.to]).chain(&words[aux.to..n.to]).cloned().collect())
        }
        (_, _, None, Some(_)) => {
            let (subject, aux) = (child("subject")?, child("aux")?);
            let asks_if_open = words.get(aux.to).is_some_and(|word| word.text == "open");
            let exchange = subject.to - subject.from == 1 && modal_exchange(
                &words[aux.from].text, &words[subject.from].text, words[..n.to].get(aux.to));
            if words[aux.from].text != "is" && !exchange {
                return None;
            }
            (asks_if_open, words[aux.from..aux.to].iter().chain(&words[subject.from..subject.to])
                .chain(&words[aux.to..n.to]).cloned().collect())
        }
        _ => return None,
    };
    clause.push(words.last()?.clone());
    let forms = match preferred_forms(dialogue::child_candidates(&clause), |_| true)? {
        Ok(forms) => forms,
        // On newly considered shapes the ordinary child path still decides
        // whether it can project the question or must report truncation.
        Err(()) => return legacy_site.then_some(Err(())),
    };
    // Keep every peer of a contextual or newly projected form. An
    // unsupported peer can still go through the compatibility reader.
    if forms.iter().any(|(_, form)| contextual_site(form) || matches!(form,
        Form::Route { query: Route::Near, destination: Some(_) } | Form::Meal(None)
        | Form::Goods { action: Goods::Borrow { .. }, item: Some(_), count: None }
        | Form::Payment(Payment::Credit | Payment::Later)))
    {
        return Some(Ok(forms));
    }
    let supported = |form: &Form| matches!(form,
        Form::Route { query: Route::Location, destination: Some(_) }
        | Form::Work(Work::Hours { place: Some(_), .. }));
    if !forms.iter().any(|(_, form)| supported(form)) {
        None
    } else if forms.iter().all(|(_, form)| supported(form)) {
        Some(Ok(forms))
    } else {
        Some(Err(()))
    }
}

pub(super) fn goods_questions(tree: &Tree, words: &[Word], node: usize) -> Option<Result<Vec<LocalForm>, ()>> {
    use dialogue::{Form, Goods};
    let child = |role| tree.kid(node, role).map(|id| &tree.nodes[id]);
    let n = &tree.nodes[node];
    if child("head").is_some() {
        if !matches!(words[n.from].text.as_str(), "how" | "what") {
            return None;
        }
        let mut clause = words[n.from..n.to].to_vec();
        clause.push(words.last()?.clone());
        return preferred_forms(dialogue::child_candidates(&clause), |form|
            matches!(form, Form::Goods { action: Goods::Stock | Goods::Price, item: Some(_), count: None }));
    }
    let (front, subject, verb) = (child("front")?, child("subject")?, child("verb")?);
    if verb.to != n.to {
        return None;
    }
    let (label, action, item) = if let Some(wares) = child("wares") {
        ("stock-count", Goods::Stock, &words[wares.from])
    } else {
        let [how, much] = &words[front.from..front.to] else { return None };
        if how.text != "how" || much.text != "much" || !matches!(words[verb.from].text.as_str(), "cost" | "costs") {
            return None;
        }
        let item = match &words[subject.from..subject.to] {
            [item] => item,
            [article, item] if matches!(article.text.as_str(), "the" | "a" | "an") => item,
            _ => return None,
        };
        ("ask-price", Goods::Price, item)
    };
    let (item, _) = super::super::lexicon::lookup(&item.text).noun?;
    use crate::mcl::legend::{self, Class};
    matches!(legend::entry(item.mcl()).class, Class::Thing | Class::Material | Class::Animal)
        .then(|| Ok(vec![(label.into(), Form::Goods { action, item: Some(item), count: None })]))
}

pub(super) fn synthetic(text: &str, span: (usize, usize)) -> Word {
    let mut word = classify(text).remove(0);
    word.orig = text.to_owned();
    word.span = span;
    word
}

// Reorder the labelled constituents without reclassifying the retained words.
// Subject questions ("who works here") need no inversion.
pub(super) fn direct_words(tree: &Tree, words: &[Word], tokens: &[Token], node: usize) -> Option<Vec<Word>> {
    let n = &tree.nodes[node];
    let child = |role| tree.kid(node, role).map(|id| &tree.nodes[id]);
    let mut result = Vec::new();
    if child("head").is_some() || child("who").is_some() {
        result.extend_from_slice(&words[n.from..n.to]);
    } else {
        let subject = child("subject")?;
        if let Some(front) = child("front") {
            result.extend_from_slice(&words[front.from..front.to]);
        }
        if let Some(wares) = child("wares") {
            result.extend_from_slice(&words[wares.from..wares.to]);
        }
        let (aux, base, tail) = if let Some(aux) = child("aux") {
            let word = &words[aux.from];
            let aux_word = if word.orig == word.text { word.clone() } else { synthetic(&word.text, word.span) };
            (aux_word, None, aux.to)
        } else {
            let verb = tree.kid(node, "verb")?;
            let at = tree.nodes[verb].from;
            let leaf = tree.leaves(verb).into_iter().filter_map(|id| tree.nodes[id].leaf.as_ref())
                .find(|leaf| leaf.token == at)?;
            let lexical = tokens[at].lex.get(leaf.lex?)?;
            let v = words[at].cls.get(lexical.tag as usize)?;
            let do_form = if v.feats.contains(&"past") {
                "did"
            } else if v.feats.contains(&"third") {
                "does"
            } else {
                "do"
            };
            let word = &words[at];
            let lemma = v.lemma.unwrap_or(&word.text);
            let base = if lemma == word.orig { word.clone() } else { synthetic(lemma, word.span) };
            (synthetic(do_form, (word.span.0, word.span.0)), Some(base), at + 1)
        };
        result.push(aux);
        result.extend_from_slice(&words[subject.from..subject.to]);
        result.extend(base);
        result.extend_from_slice(&words[tail..n.to]);
    }
    Some(result)
}
