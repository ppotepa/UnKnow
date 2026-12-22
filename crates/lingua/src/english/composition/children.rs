//! The questions of a composition, one child at a time: each is read in a state kept in the result (`ChildState`).
//! A child with a graph reading through the chart reader is `Projected`; one read by the shape of its words is
//! `Compatibility`, counted as such; one nobody reads is `Unresolved`.

use super::*;
use super::super as english;
use std::cell::Cell;

thread_local! {
    /// Whether this thread reads a child through the chart reader before any shape of words (default on; with it off the
    /// shapes stay first and the chart reads only children no shape reads).
    static GRAPH_FIRST: Cell<bool> = const { Cell::new(true) };
}

/// Switches the graph-first reading of children on or off for this thread.
pub fn set_graph_children(on: bool) {
    GRAPH_FIRST.with(|c| c.set(on));
}

/// Whether children are read through the chart reader first.
pub fn graph_children() -> bool {
    GRAPH_FIRST.with(Cell::get)
}

pub(super) type LocalForm = (String, dialogue::Form);

fn direct_surface(words: &[Word]) -> Option<String> {
    let mut line = words.iter().map(|word| word.orig.as_str()).collect::<Vec<_>>().join(" ");
    line.get_mut(..1)?.make_ascii_uppercase();
    line.push('?');
    Some(line)
}

// Reordering can change adjacent proper-name or lexical-unit classes. Split
// possessives and some contractions can also change when rendered and read back.
pub(super) fn can_reuse_classes(words: &[Word]) -> bool {
    words.iter().all(|word| word.orig.eq_ignore_ascii_case(&word.text) && !word.orig.starts_with('\''))
        && !words.windows(2).enumerate().any(|(i, pair)| {
            ((i == 0 || pair[0].cap) && pair[1].cap)
                || english::lexicon::UNITS.iter().any(|unit| {
                    unit.split_once(' ').is_some_and(|(first, second)| pair[0].text == first && pair[1].text == second)
                })
        })
}

fn normalized_form_reading(form: &dialogue::Form) -> Option<english::Reading> {
    use dialogue::{Alias, Detail, Form, Goods, Kin, Residence, Route, Work};
    use english::{moves, Concept};
    let analysis = match *form {
        Form::Detail(Detail::Name) => moves::detail(Detail::Name),
        Form::DayAccount { yesterday } => moves::day_account(yesterday),
        Form::Kin(Kin::Spouse) => moves::kin(Kin::Spouse, Concept::Spouse),
        Form::Kin(Kin::Children) => moves::kin(Kin::Children, Concept::Child),
        Form::Kin(Kin::Housemates) => moves::kin(Kin::Housemates, Concept::Family),
        Form::Route { query: Route::Bearing, destination: Some(destination) } => moves::route(Route::Bearing, destination),
        Form::Work(query @ (Work::At(place) | Work::Manager(place))) if place != Concept::Place => moves::work(query),
        Form::Alias(Alias::Help) => moves::alias(Alias::Help),
        Form::Condition { query, today } => moves::condition(query, today),
        Form::Residence(Residence::Where) => moves::residence(None),
        Form::Goods { action: Goods::Available, item: Some(item), count: None } => moves::goods(Goods::Available, item, None, None),
        _ => return None,
    };
    analysis.readings.into_iter().next()
}

fn normalized_question_reading(words: &[Word]) -> Option<english::Reading> {
    use english::{lexicon, speech};
    use crate::mcl::legend::{self, Class};

    match words {
        [head, subject, verb, item] if head.text == "do" && subject.text == "you" && verb.text == "sell" => {
            let (item, _) = lexicon::lookup(&item.text).noun?;
            matches!(legend::entry(item.mcl()).class, Class::Thing | Class::Material | Class::Animal)
                .then(|| speech::sell_query(item))
        }
        [head, subject, adjective] if head.text == "is" && subject.text == "it" && adjective.text == "late" =>
            Some(speech::late_query()),
        [head, copula, subject] if head.text == "who" && copula.text == "are" && subject.text == "you" =>
            Some(speech::who_are_you_query()),
        _ => None,
    }
}


/// Whether a direct child is a polite request to the addressee rather than a question: a yes/no clause of "you" with a
/// past-form modal ("Could you spare some bread?"). Under a hedge ("I was wondering if ...") it asks for the deed, so
/// the request reader of the older route keeps it and the chart does not turn it into a question.
fn asks_a_favour(surface: &str) -> bool {
    use english::plan::Modal;
    use english::segment::{segment_checked, ClauseForm};
    use english::token::tokenize;
    let tokens = tokenize(surface);
    let words: Vec<&str> = tokens.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
    let (cuts, _) = segment_checked(&words);
    let Some(cut) = cuts.first() else { return false };
    let Some(root) = cut.segments.iter().find(|s| s.parent.is_none()) else { return false };
    root.form == ClauseForm::YesNo
        && root.subject.as_ref().is_some_and(|s| s.len() == 1 && cut.words.get(s.start).is_some_and(|w| w == "you"))
        && root.readings.iter().any(|r| matches!(r.group.modal, Some(Modal::Could | Modal::Would)))
}

/// The readings of a direct child through the chart reader, in direct order: each a `Projected` child whose completion
/// wording is the direct line. None when the chart reads nothing, or its search was cut short.
fn graph_questions(tree: &Tree, words: &[Word], tokens: &[Token], id: usize, at: (usize, usize)) -> Option<Vec<Question>> {
    let surface = direct_surface(&direct_words(tree, words, tokens, id)?)?;
    // A question the dialogue constructions know is read as the line alone is read ("Good morning, what is your name?" asks
    // what "What is your name?" asks): the older route takes its plain wording, so the chart's own graph of it stands back.
    if asks_a_favour(&surface) || preferred_forms(dialogue::child_candidates(&classify(&surface)), |_| true).is_some() {
        return None;
    }
    let readings = graph::child_readings(&surface, &english::LanguageContext::everything())?;
    if readings.is_empty() {
        return None;
    }
    // A child that holds a pronoun of the listener's mention list ("whether you like it") is read in that context by the
    // listener, so it stays deferred; the chart reading of the clause alone would lose the referent.
    if readings.iter().any(|reading| english::reference::needs_mentions(&reading.utt)) {
        return None;
    }
    Some(readings.into_iter().map(|reading| Question {
        span: at, child: QuestionChild::Projected(Box::new(reading), Some(surface.as_str().into())), form: None,
    }).collect())
}

pub(super) fn questions_of(composition: &Composition, tree: &Tree, words: &[Word], tokens: &[Token], id: usize, text: &str) -> Option<Vec<Question>> {
    let n = &tree.nodes[id];
    if n.to - n.from < 2 {
        return None;
    }
    let forms = local_questions(tree, words, id).or_else(|| goods_questions(tree, words, id));
    let at = span(tree, words, id);
    let unresolved = || vec![Question { span: at, child: QuestionChild::Unresolved, form: None }];
    // A child that holds a composition of its own (a connector of the grammar among its words) is read as one, in the
    // limits of `nested`; a child with no connector is not looked at twice.
    if words[n.from..n.to].iter().any(|word| composition.connector(&word.text)) {
        match nested::nest(composition, text, at) {
            nested::Nest::Inside(turn) => return Some(vec![Question { span: at, child: QuestionChild::Composed(turn), form: None }]),
            nested::Nest::Beyond => return Some(vec![Question { span: at, child: QuestionChild::Beyond, form: None }]),
            nested::Nest::No => {}
        }
    }
    if let Some(forms) = forms {
        let Ok(forms) = forms else { return Some(unresolved()); };
        return forms.into_iter().map(|form| {
            let reading = match form.1 {
                dialogue::Form::Route { query: query @ (dialogue::Route::Location | dialogue::Route::Near), destination: Some(destination) } =>
                    english::moves::route(query, destination).readings.into_iter().next(),
                dialogue::Form::Work(query @ dialogue::Work::Hours { place: Some(_), .. }) =>
                    english::moves::work(query).readings.into_iter().next(),
                dialogue::Form::Meal(None) => english::moves::meal(None).readings.into_iter().next(),
                dialogue::Form::Goods { action: action @ (dialogue::Goods::Stock | dialogue::Goods::Price
                    | dialogue::Goods::Borrow { .. }), item: Some(item), count: None } =>
                    english::moves::goods(action, item, None, None).readings.into_iter().next(),
                dialogue::Form::Payment(action @ (dialogue::Payment::Credit | dialogue::Payment::Later)) =>
                    english::moves::payment(action).readings.into_iter().next(),
                _ => None,
            };
            let child = match reading {
                Some(reading) => QuestionChild::Projected(Box::new(reading), None),
                // the keeper of a site spoken of ("who runs it") asks what owning it asks: the form is the same, and the older reader
                // has no verb "run" for it, so the plain wording of the form stands for the clause
                None if matches!(form.1, dialogue::Form::SiteOwner) => QuestionChild::Compatibility("Who owns it?".to_string()),
                None => QuestionChild::Compatibility(direct_surface(&direct_words(tree, words, tokens, id)?)?),
            };
            Some(Question { span: at, child, form: Some(form) })
        }).collect();
    }
    // Where the chart reader reads the child, its graph stands and no shape of words is tried (`set_graph_children`).
    if graph_children() {
        if let Some(found) = graph_questions(tree, words, tokens, id, at) {
            return Some(found);
        }
    }
    let reading = match &words[n.from..n.to] {
        [where_, a, b, verb, time] if where_.text == "where" && verb.text == "sleep" && time.text == "tonight"
            && ((tree.kid(id, "head").is_some() && a.text == "can" && b.text == "i")
                || (tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
                    && tree.kid(id, "aux").is_some() && a.text == "i" && b.text == "can")) => {
            use english::{Act, Arg, Concept, Content, Time, Wh};
            // The complete question carries a present-day qualifier in the existing reader.
            let mut content = Content::new(Concept::Sleep);
            content.agent = Arg::Speaker;
            content.place = Arg::Asked;
            content.time = Time::Today;
            let mut reading = english::read::question_reading((Act::AskWh(Wh::Where), content));
            reading.confidence = 92;
            Some(reading)
        }
        [where_, a, b, verb] if where_.text == "where" && verb.text == "sleep" => {
            if tree.kid(id, "head").is_some() && b.text == "i" {
                english::speech::sleep_place_query(&a.text)
            } else if tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
                && tree.kid(id, "aux").is_some() && a.text == "i" {
                english::speech::sleep_place_query(&b.text)
            } else {
                None
            }
        }
        [what, unit, a, b] if what.text == "what" &&
            ((tree.kid(id, "head").is_some() && a.text == "is" && b.text == "it") ||
             (tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
                 && tree.kid(id, "aux").is_some() && a.text == "it" && b.text == "is")) => {
            let content = match unit.text.as_str() {
                "time" => Some(english::read::clock_content()),
                "day" => Some(english::read::calendar_content(english::Arg::Thing {
                    concept: english::Concept::Day, det: english::Det::The, referent: None,
                })),
                _ => None,
            };
            content.map(english::read::question_reading)
        }
        [how, old, a, b] if how.text == "how" && old.text == "old" => {
            if tree.kid(id, "head").is_some() {
                english::speech::age_query(&b.text, &a.text)
            } else if tree.kid(id, "subject").is_some() && tree.kid(id, "aux").is_some() {
                english::speech::age_query(&a.text, &b.text)
            } else {
                None
            }
        }
        [where_, aux, subject, verb] if tree.kid(id, "head").is_some()
            && where_.text == "where" && aux.text == "do" && subject.text == "you" =>
            english::speech::personal_place_query(&verb.text),
        [where_, subject, verb] if tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
            && tree.kid(id, "verb").is_some() && where_.text == "where" && subject.text == "you" =>
            english::speech::personal_place_query(&verb.text),
        [what, aux, subject, verb] if tree.kid(id, "head").is_some()
            && what.text == "what" && aux.text == "do" && verb.text == "do" =>
            english::speech::occupation_query(&subject.text),
        [what, subject, verb] if tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
            && tree.kid(id, "verb").is_some() && what.text == "what" && verb.text == "do" =>
            english::speech::occupation_query(&subject.text),
        [head, subject, verb, article, relation] if verb.text == "have" && article.text == "a"
            && ((head.text == "do" && tree.kid(id, "head").is_some())
                || (tree.kid(id, "polar").is_some() && tree.kid(id, "subject").is_some() && tree.kid(id, "verb").is_some())) =>
            english::speech::kinship_query(&subject.text, &relation.text),
        _ => None,
    };
    // A reading made by the shape of the words is `Compatibility`; the others come from the chart.
    let shaped = reading.is_some();
    let readings = match reading {
        Some(reading) => vec![reading],
        None => match polar_preferences(tree, words, id, text) {
            Some(Err(())) => return Some(unresolved()),
            Some(Ok(readings)) => readings,
            None => Vec::new(),
        },
    };
    if readings.is_empty() {
        let mut clause = direct_words(tree, words, tokens, id)?;
        let reuse = can_reuse_classes(&clause);
        let surface;
        let forms = if reuse {
            clause.push(synthetic("?", (at.1, at.1)));
            let forms = preferred_forms(dialogue::child_candidates(&clause), |_| true);
            if matches!(forms, Some(Err(()))) { return Some(unresolved()); }
            clause.pop();
            surface = direct_surface(&clause)?;
            forms
        } else {
            surface = direct_surface(&clause)?;
            preferred_forms(dialogue::child_candidates(&classify(&surface)), |_| true)
        };
        let candidate = |form: Option<LocalForm>| {
            let reading = if reuse {
                match &form {
                    Some((_, form)) => normalized_form_reading(form).map(|reading| (reading, false)),
                    None => normalized_question_reading(&clause).map(|reading| (reading, true)),
                }
            } else { None };
            let child = match reading {
                Some((reading, false)) => QuestionChild::Projected(Box::new(reading), Some(surface.as_str().into())),
                Some((reading, true)) => QuestionChild::Shaped(Box::new(reading), Some(surface.as_str().into())),
                None => QuestionChild::Compatibility(surface.clone()),
            };
            Question { span: at, child, form }
        };
        return match forms {
            Some(Ok(forms)) => Some(forms.into_iter().map(|form| candidate(Some(form))).collect()),
            Some(Err(())) => Some(unresolved()),
            None => Some(vec![candidate(None)]),
        };
    }
    Some(readings.into_iter().map(|reading| Question {
        span: at,
        child: if shaped { QuestionChild::Shaped(Box::new(reading), None) } else { QuestionChild::Projected(Box::new(reading), None) },
        form: None,
    }).collect())
}

