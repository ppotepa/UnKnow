//! Local questions under an opening, conjunction or request for information.
//! The chart supplies boundaries and roles. Only the listener can bind a
//! projected question or authorise a response.
use super::{
    dialogue,
    graph::{
        self,
        classes::{classify, has, Word},
    },
};
use grammar::{Grammar, Lex, Parse, Token, Tree};
pub use grammar::ExpectationLimit;
use std::sync::OnceLock;

mod preferences;
mod repair;
pub(crate) use self::repair::repaired_line;
use self::preferences::polar_preferences;
use self::preferences::preferred_forms;
use self::preferences::local_questions;
use self::preferences::goods_questions;
use self::preferences::synthetic;
use self::preferences::direct_words;

const SPEC: &str = include_str!("../../../../languages/en/complex.txt");

struct Composition {
    grammar: Grammar,
    connectors: Vec<String>,
}

impl Composition {
    fn compile(spec: &str) -> Result<Self, String> {
        let grammar = Grammar::compile(spec)?;
        let connectors = grammar.literal_choices("Connector")
            .filter(|words| !words.is_empty())
            .ok_or("Connector must list literal words")?
            .into_iter().map(str::to_owned).collect();
        for (id, construction) in grammar.constructions().iter().enumerate() {
            let labels: std::collections::BTreeSet<_> = grammar.construction_labels(id).collect();
            if !matches!(construction.means.as_str(), "direct" | "embedded")
                || !labels.contains("first")
                || labels.contains("second") != labels.contains("join")
                || labels.contains("third") != labels.contains("last_join")
                || (labels.contains("third") && !labels.contains("second"))
                || labels.contains("request") != (construction.means == "embedded")
                || labels.iter().any(|label| !matches!(*label, "opening" | "request" | "first" | "join" | "second" | "last_join" | "third" | "denies"))
            {
                return Err(format!("invalid labels or meaning in {}", construction.name));
            }
        }
        Ok(Self { grammar, connectors })
    }

    fn connector(&self, word: &str) -> bool {
        self.connectors.iter().any(|connector| connector == word)
    }
}

fn grammar() -> &'static Composition {
    static G: OnceLock<Composition> = OnceLock::new();
    G.get_or_init(|| {
        Composition::compile(SPEC).expect("checked English question grammar")
    })
}

/// One child with its original byte range and the direct form accepted
/// by both existing readers. The range excludes the joining punctuation.
#[derive(Clone, Debug)]
pub struct Question {
    pub span: (usize, usize),
    child: QuestionChild,
    /// The local construction and meaning needed by the listener's binding policy.
    pub form: Option<(String, dialogue::Form)>,
}

#[derive(Clone, Debug)]
enum QuestionChild {
    Projected(Box<super::Reading>, Option<Box<str>>),
    Compatibility(String),
    Unresolved,
}

impl Question {
    /// Analysis of this child from its own graph, without reading its diagnostic wording.
    pub fn analysis(&self) -> Option<super::Analysis> {
        self.reading().cloned().map(super::Analysis::from_reading)
    }

    pub fn reading(&self) -> Option<&super::Reading> {
        match &self.child {
            QuestionChild::Projected(reading, _) => Some(reading),
            QuestionChild::Compatibility(_) | QuestionChild::Unresolved => None,
        }
    }

    pub fn surface<'a>(&'a self, original: &'a str) -> Option<&'a str> {
        match &self.child {
            QuestionChild::Projected(..) => original.get(self.span.0..self.span.1),
            QuestionChild::Compatibility(line) => Some(line),
            QuestionChild::Unresolved => None,
        }
    }

    /// The wording used when this construction completes a child in direct order.
    pub fn completion<'a>(&'a self, original: &'a str) -> Option<&'a str> {
        match &self.child {
            QuestionChild::Projected(_, Some(line)) => Some(line),
            _ => self.surface(original),
        }
    }
}

#[derive(Debug)]
pub struct Turn {
    parse: Parse,
    embedded: bool,
    incomplete: bool,
    pub greeting: bool,
    /// A "no" stood in front of the question: the listener's last reading was wrong, and the questions
    /// say again what was meant.
    pub denies: bool,
    denial: Option<(usize, usize)>,
    pub listener: Option<String>,
    pub questions: Vec<Question>,
}

impl Turn {
    pub fn name(&self) -> &str {
        &self.parse.tree.nodes[0].sym
    }
    /// The bytes of the "no" that denies the reading before it.
    pub fn denial(&self) -> Option<std::ops::Range<usize>> {
        self.denial.map(|(from, to)| from..to)
    }
    pub fn is_embedded(&self) -> bool {
        self.embedded
    }

    pub fn is_incomplete(&self) -> bool {
        self.incomplete || self.questions.iter().any(|q| matches!(q.child, QuestionChild::Unresolved))
    }

    pub fn rank(&self) -> (bool, u32) {
        (!self.embedded, self.parse.penalty)
    }
}

fn tokens(composition: &Composition, words: &[Word]) -> Vec<Token> {
    let g = &composition.grammar;
    let mut tokens = graph::tokens(g, words);
    let atom = g.class("ATOM").unwrap();
    for (t, w) in tokens.iter_mut().zip(words) {
        if !has(w, "END") && !composition.connector(&w.text) {
            t.lex.push(Lex { class: atom, feats: 0, penalty: 0, tag: 0 });
        }
    }
    tokens
}

fn span(tree: &Tree, words: &[Word], node: usize) -> (usize, usize) {
    let n = &tree.nodes[node];
    (words[n.from].span.0, words[n.to - 1].span.1)
}

type LocalForm = (String, dialogue::Form);

fn direct_surface(words: &[Word]) -> Option<String> {
    let mut line = words.iter().map(|word| word.orig.as_str()).collect::<Vec<_>>().join(" ");
    line.get_mut(..1)?.make_ascii_uppercase();
    line.push('?');
    Some(line)
}

// Reordering can change adjacent proper-name or lexical-unit classes. Split
// possessives and some contractions can also change when rendered and read back.
fn can_reuse_classes(words: &[Word]) -> bool {
    words.iter().all(|word| word.orig.eq_ignore_ascii_case(&word.text) && !word.orig.starts_with('\''))
        && !words.windows(2).enumerate().any(|(i, pair)| {
            ((i == 0 || pair[0].cap) && pair[1].cap)
                || super::lexicon::UNITS.iter().any(|unit| {
                    unit.split_once(' ').is_some_and(|(first, second)| pair[0].text == first && pair[1].text == second)
                })
        })
}

fn normalized_form_reading(form: &dialogue::Form) -> Option<super::Reading> {
    use dialogue::{Alias, Detail, Form, Goods, Kin, Residence, Route, Work};
    use super::{moves, Concept};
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

fn normalized_question_reading(words: &[Word]) -> Option<super::Reading> {
    use super::{lexicon, speech};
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

/// No arbitrary sentence splitting. Both sides of a join need a question
/// head and the caller must still check each local reading in context.
pub fn parse(text: &str) -> Option<Turn> {
    parses(text).into_iter().next()
}

/// Outer alternatives keep their trees and source spans until the listener
/// chooses how to interpret the turn.
pub fn parses(text: &str) -> Vec<Turn> {
    parses_with(grammar(), text)
}

fn parses_with(composition: &Composition, text: &str) -> Vec<Turn> {
    const MAX_TURNS: usize = 64;
    let words = classify(text);
    if words.len() > graph::MAX_WORDS + 1 || !dialogue::single_turn(text, &words) {
        return Vec::new();
    }
    // A fully analysed complement outranks an opaque direct clause even
    // if a lexical verb also has a cheaper auxiliary reading ("do").
    let g = &composition.grammar;
    let tokens = tokens(composition, &words);
    // Under the search budget: a cut search is noted, and its parses are the ones the budgeted search still gives.
    let alternatives = graph::alternatives_noted(g, &words, &tokens);
    let mut parses = alternatives.parses;
    if alternatives.incomplete && parses.is_empty() { parses = graph::parse_noted(g, &words, &tokens).outcome.parses; }
    let embedded = |parse: &Parse| g.constructions()[parse.construction].means == "embedded";
    parses.sort_by_key(|parse| (!embedded(parse), parse.penalty));
    let mut turns = Vec::new();
    for parse in parses {
        let is_embedded = embedded(&parse);
        if let Some(candidates) = turn_of(parse, &words, &tokens, text, is_embedded, MAX_TURNS - turns.len(), alternatives.incomplete) {
            let incomplete = candidates.iter().any(Turn::is_incomplete);
            turns.extend(candidates);
            if incomplete { break; }
        }
    }
    turns
}

fn turn_of(parse: Parse, words: &[Word], tokens: &[Token], text: &str, embedded: bool, remaining: usize, incomplete: bool) -> Option<Vec<Turn>> {
    let tree = &parse.tree;
    let greeting = tree.find("greeting").is_some();
    let denial = tree.find("denies").map(|id| span(tree, words, id));
    let denies = denial.is_some();
    let listener = tree.find("listener").map(|id| {
        let (i, j) = span(tree, words, id);
        text[i..j].to_owned()
    });
    if incomplete || remaining == 0 {
        return Some(vec![Turn { parse, embedded, incomplete: true, greeting, denies, denial, listener, questions: Vec::new() }]);
    }
    let mut combinations = vec![Vec::new()];
    for id in std::iter::once(tree.kid(0, "first")?).chain(tree.kid(0, "second")).chain(tree.kid(0, "third")) {
        let alternatives = questions_of(tree, words, tokens, id, text)?;
        if combinations.len() * alternatives.len() > remaining {
            return Some(vec![Turn { parse, embedded, incomplete: true, greeting, denies, denial, listener, questions: Vec::new() }]);
        }
        combinations = combinations.into_iter().flat_map(|previous| {
            alternatives.iter().map(move |next| {
                let mut questions = previous.clone();
                questions.push(next.clone());
                questions
            })
        }).collect();
    }
    Some(combinations.into_iter().map(|questions| Turn {
        parse: parse.clone(), embedded, incomplete, greeting, denies, denial, listener: listener.clone(), questions,
    }).collect())
}

fn questions_of(tree: &Tree, words: &[Word], tokens: &[Token], id: usize, text: &str) -> Option<Vec<Question>> {
    let n = &tree.nodes[id];
    if n.to - n.from < 2 {
        return None;
    }
    let forms = local_questions(tree, words, id).or_else(|| goods_questions(tree, words, id));
    let at = span(tree, words, id);
    let unresolved = || vec![Question { span: at, child: QuestionChild::Unresolved, form: None }];
    if let Some(forms) = forms {
        let Ok(forms) = forms else { return Some(unresolved()); };
        return forms.into_iter().map(|form| {
            let reading = match form.1 {
                dialogue::Form::Route { query: query @ (dialogue::Route::Location | dialogue::Route::Near), destination: Some(destination) } =>
                    super::moves::route(query, destination).readings.into_iter().next(),
                dialogue::Form::Work(query @ dialogue::Work::Hours { place: Some(_), .. }) =>
                    super::moves::work(query).readings.into_iter().next(),
                dialogue::Form::Meal(None) => super::moves::meal(None).readings.into_iter().next(),
                dialogue::Form::Goods { action: action @ (dialogue::Goods::Stock | dialogue::Goods::Price
                    | dialogue::Goods::Borrow { .. }), item: Some(item), count: None } =>
                    super::moves::goods(action, item, None, None).readings.into_iter().next(),
                dialogue::Form::Payment(action @ (dialogue::Payment::Credit | dialogue::Payment::Later)) =>
                    super::moves::payment(action).readings.into_iter().next(),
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
    let reading = match &words[n.from..n.to] {
        [where_, a, b, verb, time] if where_.text == "where" && verb.text == "sleep" && time.text == "tonight"
            && ((tree.kid(id, "head").is_some() && a.text == "can" && b.text == "i")
                || (tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
                    && tree.kid(id, "aux").is_some() && a.text == "i" && b.text == "can")) => {
            use super::{Act, Arg, Concept, Content, Time, Wh};
            // The complete question carries a present-day qualifier in the existing reader.
            let mut content = Content::new(Concept::Sleep);
            content.agent = Arg::Speaker;
            content.place = Arg::Asked;
            content.time = Time::Today;
            let mut reading = super::read::question_reading((Act::AskWh(Wh::Where), content));
            reading.confidence = 92;
            Some(reading)
        }
        [where_, a, b, verb] if where_.text == "where" && verb.text == "sleep" => {
            if tree.kid(id, "head").is_some() && b.text == "i" {
                super::speech::sleep_place_query(&a.text)
            } else if tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
                && tree.kid(id, "aux").is_some() && a.text == "i" {
                super::speech::sleep_place_query(&b.text)
            } else {
                None
            }
        }
        [what, unit, a, b] if what.text == "what" &&
            ((tree.kid(id, "head").is_some() && a.text == "is" && b.text == "it") ||
             (tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
                 && tree.kid(id, "aux").is_some() && a.text == "it" && b.text == "is")) => {
            let content = match unit.text.as_str() {
                "time" => Some(super::read::clock_content()),
                "day" => Some(super::read::calendar_content(super::Arg::Thing {
                    concept: super::Concept::Day, det: super::Det::The, referent: None,
                })),
                _ => None,
            };
            content.map(super::read::question_reading)
        }
        [how, old, a, b] if how.text == "how" && old.text == "old" => {
            if tree.kid(id, "head").is_some() {
                super::speech::age_query(&b.text, &a.text)
            } else if tree.kid(id, "subject").is_some() && tree.kid(id, "aux").is_some() {
                super::speech::age_query(&a.text, &b.text)
            } else {
                None
            }
        }
        [where_, aux, subject, verb] if tree.kid(id, "head").is_some()
            && where_.text == "where" && aux.text == "do" && subject.text == "you" =>
            super::speech::personal_place_query(&verb.text),
        [where_, subject, verb] if tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
            && tree.kid(id, "verb").is_some() && where_.text == "where" && subject.text == "you" =>
            super::speech::personal_place_query(&verb.text),
        [what, aux, subject, verb] if tree.kid(id, "head").is_some()
            && what.text == "what" && aux.text == "do" && verb.text == "do" =>
            super::speech::occupation_query(&subject.text),
        [what, subject, verb] if tree.kid(id, "front").is_some() && tree.kid(id, "subject").is_some()
            && tree.kid(id, "verb").is_some() && what.text == "what" && verb.text == "do" =>
            super::speech::occupation_query(&subject.text),
        [head, subject, verb, article, relation] if verb.text == "have" && article.text == "a"
            && ((head.text == "do" && tree.kid(id, "head").is_some())
                || (tree.kid(id, "polar").is_some() && tree.kid(id, "subject").is_some() && tree.kid(id, "verb").is_some())) =>
            super::speech::kinship_query(&subject.text, &relation.text),
        _ => None,
    };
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
                    Some((_, form)) => normalized_form_reading(form),
                    None => normalized_question_reading(&clause),
                }
            } else { None };
            let child = match reading {
                Some(reading) => QuestionChild::Projected(Box::new(reading), Some(surface.as_str().into())),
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
        span: at, child: QuestionChild::Projected(Box::new(reading), None), form: None,
    }).collect())
}

#[derive(Default, Debug)]
pub struct Predictions {
    pub terminals: Vec<String>,
    pub paths: Vec<String>,
    pub limits: std::collections::BTreeSet<ExpectationLimit>,
    pub outer_chart: grammar::ChartSize,
}

/// Follow a direct question into its child charts, including when only
/// the head has been heard. ATOM is a boundary marker, never a suggestion.
/// The outer chart supplies the role for an embedded continuation itself.
pub fn expectations(prefix: &str) -> Predictions {
    expectations_with(grammar(), prefix)
}

fn expectations_with(composition: &Composition, prefix: &str) -> Predictions {
    let mut words = classify(prefix);
    if words.len() > graph::MAX_WORDS + 1 || !dialogue::single_turn(prefix, &words) {
        return Predictions::default();
    }
    let g = &composition.grammar;
    let outer = graph::parse_noted(g, &words, &tokens(composition, &words)).outcome;
    let direct = outer.parses.iter().find(|p| g.constructions()[p.construction].means == "direct");
    let mut result = Predictions::default();
    if words.last().is_some_and(|w| w.text.is_empty()) {
        words.pop();
    }
    if words.is_empty() {
        return result;
    }
    let collect =
        |result: &mut Predictions, chart: &Grammar, input: &[Token], said: &[Word], parent: &str, outer: bool, can_join: bool| {
            let search = graph::expectation_noted(chart, said, input);
            if outer {
                result.outer_chart = search.chart;
            }
            result.limits.extend(search.limits);
            // A chart cut short by the budget gives no expectation (the search is noted, as a cut parse is).
            if search.exhausted.is_some() {
                return;
            }
            for e in search.paths {
                let spec = &chart.constructions()[e.construction];
                let name = &spec.name;
                if e.terminal == "ATOM" || (outer && e.terminal == "END" && spec.means == "direct") {
                    continue;
                }
                if outer && !can_join && spec.means == "direct" && e.path.first().is_some_and(|role| role == "join" || role == "last_join") {
                    continue;
                }
                let connector = e.terminal.strip_prefix('"').and_then(|t| t.strip_suffix('"'))
                    .is_some_and(|word| composition.connector(word));
                if outer && e.path.is_empty() && e.terminal != "END" && !connector {
                    continue;
                }
                let mut path = format!("{parent}{name}");
                for role in e.path {
                    path.push('.');
                    path.push_str(&role);
                }
                result.paths.push(format!("{path}={}", e.terminal));
                result.terminals.push(e.terminal);
            }
        };
    let (parent, child) = direct
        .and_then(|p| {
            let label = ["third", "second", "first"].into_iter().find(|label| p.tree.kid(0, label).is_some())?;
            let node = &p.tree.nodes[p.tree.kid(0, label)?];
            Some((format!("{}.{label}.", p.tree.nodes[0].sym), words.get(node.from..node.to)?))
        })
        .unwrap_or_else(|| (String::new(), &words[..]));
    graph::with_grammar(|sentence| {
        collect(&mut result, sentence, &graph::tokens(sentence, child), child, &parent, false, false)
    });
    let turn = dialogue::grammar();
    collect(&mut result, turn, &graph::tokens(turn, child), child, &parent, false, false);
    let can_join = result.terminals.iter().any(|t| t == "END");
    collect(&mut result, g, &tokens(composition, &words), &words[..], "", true, can_join);
    result.paths.sort();
    result.paths.dedup();
    result.terminals.sort();
    result.terminals.dedup();
    result
}

#[cfg(test)]
mod tests;
