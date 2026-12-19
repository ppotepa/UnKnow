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

fn polar_preferences(tree: &Tree, words: &[Word], node: usize, text: &str) -> Option<Result<Vec<super::Reading>, ()>> {
    tree.kid(node, "polar")?;
    let subject = &tree.nodes[tree.kid(node, "subject")?];
    let verb = &tree.nodes[tree.kid(node, "verb")?];
    let end = tree.nodes[node].to;
    if subject.to != verb.from || words[verb.from].text != "like" {
        return None;
    }
    let clause = text.get(words[subject.from].span.0..words[end - 1].span.1)?;
    Some(graph::child_readings(clause, &super::LanguageContext::everything())
        .ok_or(())
        .and_then(|readings| {
            let projected: Vec<_> = readings.iter().filter_map(preference_reading).collect();
            if projected.is_empty() || projected.len() == readings.len() { Ok(projected) } else { Err(()) }
        }))
}

fn preference_reading(reading: &super::Reading) -> Option<super::Reading> {
    use crate::mcl::{Act, Ent, Node, Role};

    let (mut message, lost) = super::speech::heard(reading);
    let [Node::Ev { concept, roles, .. }, ..] = message.nodes.as_slice() else { return None };
    if message.act != Act::Assert || *concept != super::Concept::Like.mcl() || !lost.0.is_empty() {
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
    super::speech::plain_direct_question(&message.canonical(), reading.confidence)?
        .analysis.readings.into_iter().next()
}

type LocalForm = (String, dialogue::Form);

fn preferred_forms(candidates: Option<Vec<dialogue::Candidate>>, supports: impl Fn(&dialogue::Form) -> bool) -> Option<Result<Vec<LocalForm>, ()>> {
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

fn contextual_site(form: &dialogue::Form) -> bool {
    use dialogue::{Form, Route};
    match form {
        Form::SiteHours(_) => true,
        Form::Route { query, destination: None } => *query != Route::Continue,
        _ => false,
    }
}

fn modal_exchange(modal: &str, subject: &str, verb: Option<&Word>) -> bool {
    matches!(modal, "can" | "could" | "may") && subject == "i"
        && verb.is_some_and(|word| matches!(word.text.as_str(), "borrow" | "use" | "pay"))
}

fn local_questions(tree: &Tree, words: &[Word], node: usize) -> Option<Result<Vec<LocalForm>, ()>> {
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

fn goods_questions(tree: &Tree, words: &[Word], node: usize) -> Option<Result<Vec<LocalForm>, ()>> {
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
    let (item, _) = super::lexicon::lookup(&item.text).noun?;
    use crate::mcl::legend::{self, Class};
    matches!(legend::entry(item.mcl()).class, Class::Thing | Class::Material | Class::Animal)
        .then(|| Ok(vec![(label.into(), Form::Goods { action, item: Some(item), count: None })]))
}

fn synthetic(text: &str, span: (usize, usize)) -> Word {
    let mut word = classify(text).remove(0);
    word.orig = text.to_owned();
    word.span = span;
    word
}

// Reorder the labelled constituents without reclassifying the retained words.
// Subject questions ("who works here") need no inversion.
fn direct_words(tree: &Tree, words: &[Word], tokens: &[Token], node: usize) -> Option<Vec<Word>> {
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
    let alternatives = g.parse_alternatives(&tokens);
    let mut parses = alternatives.parses;
    if alternatives.incomplete && parses.is_empty() { parses = g.parse(&tokens).parses; }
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
    let outer = g.parse(&tokens(composition, &words));
    let direct = outer.parses.iter().find(|p| g.constructions()[p.construction].means == "direct");
    let mut result = Predictions::default();
    if words.last().is_some_and(|w| w.text.is_empty()) {
        words.pop();
    }
    if words.is_empty() {
        return result;
    }
    let collect =
        |result: &mut Predictions, chart: &Grammar, input: &[Token], parent: &str, outer: bool, can_join: bool| {
            let search = chart.expectation_search(input);
            if outer {
                result.outer_chart = search.chart;
            }
            result.limits.extend(search.limits);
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
        collect(&mut result, sentence, &graph::tokens(sentence, child), &parent, false, false)
    });
    let turn = dialogue::grammar();
    collect(&mut result, turn, &graph::tokens(turn, child), &parent, false, false);
    let can_join = result.terminals.iter().any(|t| t == "END");
    collect(&mut result, g, &tokens(composition, &words), "", true, can_join);
    result.paths.sort();
    result.paths.dedup();
    result.terminals.sort();
    result.terminals.dedup();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferred_local_forms_preserve_ties_and_reject_a_partially_represented_rank() {
        use dialogue::{Candidate, Form, Hours, Work};
        use super::super::Concept;

        let parse = dialogue::candidates("Is the inn open?").into_iter().next().unwrap().parse;
        let site = |place| Form::Work(Work::Hours { place: Some(place), when: Hours::Now });
        let supported = |form: &Form| matches!(form, Form::Work(Work::Hours { .. }));
        let inn = site(Concept::Inn);
        let shrine = site(Concept::Shrine);
        let unprojected = Form::Work(Work::Open(Some(Concept::Inn)));
        let candidates = |forms: &[Form]| Some(forms.iter().cloned().map(|form| Candidate { form, parse: parse.clone() }).collect());

        let forms = preferred_forms(candidates(&[inn.clone(), inn.clone(), shrine.clone()]), supported).unwrap().unwrap();
        assert_eq!(forms.into_iter().map(|(_, form)| form).collect::<Vec<_>>(), [inn.clone(), shrine]);
        assert!(matches!(preferred_forms(candidates(&[inn, unprojected]), supported), Some(Err(()))));
    }

    #[test]
    fn contextual_sites_keep_the_child_span_and_compatibility_form() {
        use dialogue::{Form, Hours, Route};

        for (input, child, direct, expected) in [
            ("Hi, is it open?", "is it open", "Is it open?", Form::SiteHours(Hours::Now)),
            ("Do you know whether it is open at night?", "whether it is open at night",
                "Is it open at night?", Form::SiteHours(Hours::Night)),
            ("Hi, when does it open?", "when does it open", "When does it open?",
                Form::SiteHours(Hours::Opening)),
            ("Where is the well and is it nearby?", "is it nearby", "Is it nearby?",
                Form::Route { query: Route::Near, destination: None }),
            ("Could you tell me whether it is nearby?", "whether it is nearby", "Is it nearby?",
                Form::Route { query: Route::Near, destination: None }),
            ("Could you tell me how far it is?", "how far it is", "How far is it?",
                Form::Route { query: Route::Distance, destination: None }),
            ("Hi, how long is the walk?", "how long is the walk", "How long is the walk?",
                Form::Route { query: Route::Duration, destination: None }),
        ] {
            let turn = parse(input).unwrap_or_else(|| panic!("{input}"));
            let question = turn.questions.last().unwrap();
            let tree = &turn.parse.tree;
            let node = tree.kid(0, "second").or_else(|| tree.kid(0, "first")).unwrap();
            let local = local_questions(tree, &classify(input), node).unwrap().unwrap();
            assert!(!turn.is_incomplete(), "{input}");
            assert_eq!(input.get(question.span.0..question.span.1), Some(child));
            assert_eq!(question.surface(input), Some(direct));
            assert!(question.analysis().is_none(), "{input}");
            assert_eq!(dialogue::construction(direct).as_ref(), Some(&expected));
            assert_eq!(question.form.as_ref().map(|(_, form)| form), Some(&expected));
            assert!(local.iter().any(|(_, form)| form == &expected), "{input}");
        }
    }

    #[test]
    fn expletive_it_keeps_its_ordinary_reading_without_a_site() {
        let input = "Could you tell me whether it is late?";
        let turn = parse(input).unwrap();
        let [question] = turn.questions.as_slice() else { panic!("expected one child"); };
        let tree = &turn.parse.tree;
        assert!(local_questions(tree, &classify(input), tree.kid(0, "first").unwrap()).is_none());
        assert!(!turn.is_incomplete());
        assert_eq!(&input[question.span.0..question.span.1], "whether it is late");
        assert_eq!(question.surface(input), Some("whether it is late"));
        assert_eq!(question.completion(input), Some("Is it late?"));
        assert!(question.form.is_none());
        assert_eq!(question.reading(), Some(&super::super::speech::late_query()));
    }

    #[test]
    fn normalized_questions_without_dialogue_forms_keep_their_child_readings() {
        use super::super::{speech, Concept};

        for (input, child, completion, expected) in [
            ("I was wondering if you sell bread.", "if you sell bread", "Do you sell bread?",
                speech::sell_query(Concept::Bread)),
            ("Who are you and what do you do?", "Who are you", "Who are you?",
                speech::who_are_you_query()),
        ] {
            let turn = parse(input).unwrap();
            let question = &turn.questions[0];
            assert!(question.form.is_none());
            assert_eq!(question.surface(input), Some(child));
            assert_eq!(question.completion(input), Some(completion));
            assert_eq!(question.reading(), Some(&expected));
        }
    }

    #[test]
    fn normalized_child_forms_keep_selected_roles_and_compatibility_wording() {
        use super::super::speech;
        let cases = [
            ("Good morning, ", "do you have any bread", "Do you have any bread?", "stock-available", "AskIf", 80,
                "n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread given"),
            ("Could you tell me ", "whether you have bread", "Do you have bread?", "stock-available", "AskIf", 80,
                "n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread given"),
            ("Excuse me, ", "which way to the inn", "Which way to the inn?", "ask-way", "AskWh", 80,
                "n0 Ev Be theme:n1 place:n2 | n1 En D Inn given | n2 En asked"),
            ("Hello, ", "are you married", "Are you married?", "marriage", "AskIf", 80,
                "n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Spouse q:Plural"),
            ("Can you tell me ", "if you have children", "Do you have children?", "children", "AskIf", 80,
                "n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Child q:Plural"),
            ("Can you tell me ", "who lives with you", "Who lives with you?", "housemates", "AskWh", 80,
                "n0 Ev Live agent:n1 place:n2 | n1 En asked | n2 En D Home of:n3 given | n3 En addressee"),
            ("Please tell me ", "what your name is", "What is your name?", "personal-detail", "AskWh", 92,
                "n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked"),
            ("Tell me ", "who runs this shop", "Who runs this shop?", "manage-workplace", "AskWh", 80,
                "n0 Ev Labour agent:n1 place:n2 | n1 En asked | n2 En D Shop given"),
            ("Do you know ", "whether you work at the forge", "Do you work at the forge?", "work-at", "AskIf", 80,
                "n0 Ev Labour agent:n1 place:n2 | n1 En addressee | n2 En D Forge given"),
            ("Could you tell me ", "whether anyone is in trouble", "Is anyone in trouble?", "need-help", "AskWh", 92,
                "n0 Ev Need agent:n1 theme:n2 | n1 En asked | n2 En D Help"),
            ("Hi, ", "where is your home", "Where is your home?", "where-home", "AskWh", 80,
                "n0 Ev Live agent:n1 place:n2 | n1 En addressee | n2 En asked"),
            ("Hi, ", "how are you today", "How are you today?", "ask-condition-today", "AskWh", 80,
                "n0 Ev Be theme:n1 time:n2 quality:n3 | n1 En addressee | n2 En D Today | n3 En asked"),
        ];
        for (prefix, child, completion, label, act, confidence, roles) in cases {
            let input = format!("{prefix}{child}?");
            let turn = parse(&input).unwrap_or_else(|| panic!("{input}"));
            let words = classify(&input);
            let tree = &turn.parse.tree;
            let tokens = tokens(grammar(), &words);
            let mut clause = direct_words(tree, &words, &tokens, tree.kid(0, "first").unwrap()).unwrap();
            assert!(can_reuse_classes(&clause), "{input}");
            clause.push(synthetic("?", (input.len(), input.len())));
            assert_eq!(preferred_forms(dialogue::child_candidates(&clause), |_| true),
                preferred_forms(dialogue::child_candidates(&classify(completion)), |_| true), "{input}");
            let [question] = turn.questions.as_slice() else { panic!("{input}") };
            assert_eq!(question.span, (prefix.len(), prefix.len() + child.len()), "{input}");
            assert_eq!(question.surface(&input), Some(child), "{input}");
            assert_eq!(question.completion(&input), Some(completion), "{input}");
            assert_eq!(question.form.as_ref().map(|(name, _)| name.as_str()), Some(label), "{input}");
            let reading = question.reading().unwrap_or_else(|| panic!("{input}"));
            assert_eq!(reading.confidence, confidence, "{input}");
            let expected = crate::mcl::Message::parse(&format!(
                "mcl1 {act} sp:speaker ad:addressee c:Sure s:None | {roles}"
            )).unwrap();
            assert_eq!(speech::heard(reading).0.canonical(), expected.canonical(), "{input}");
        }
    }

    #[test]
    fn normalized_words_reclassify_names_lexical_units_and_contractions() {
        let phrase = |words: &[&str]| words.iter().map(|word| synthetic(word, (0, word.len()))).collect::<Vec<_>>();
        assert!(can_reuse_classes(&phrase(&["what", "is", "your", "name"])));
        assert!(!can_reuse_classes(&phrase(&["where", "is", "Sarner", "Goods"])));
        assert!(!can_reuse_classes(&phrase(&["where", "is", "the", "notice", "board"])));
        let mut words = phrase(&["what", "is", "your", "name"]);
        words[1].orig = "'s".into();
        assert!(!can_reuse_classes(&words));
    }

    #[test]
    fn normalized_contextual_forms_remain_compatibility_children() {
        use dialogue::{Form, Residence};
        for (input, surface, form) in [
            ("Could you tell me whether you live here?", "Do you live here?", Form::Residence(Residence::Here)),
            ("Excuse me, did I ask you about bread?", "Did I ask you about bread?",
                Form::Memory { event: super::super::Concept::Ask, item: Some(super::super::Concept::Bread) }),
        ] {
            let turn = parse(input).unwrap();
            let [question] = turn.questions.as_slice() else { panic!("{input}") };
            assert!(question.analysis().is_none(), "{input}");
            assert_eq!(question.form.as_ref().map(|(_, form)| form), Some(&form), "{input}");
            assert_eq!(question.surface(input), Some(surface), "{input}");
            assert_eq!(question.completion(input), Some(surface), "{input}");
        }
        assert!(!can_reuse_classes(&classify("Who runs North Market?")));
        assert!(!can_reuse_classes(&classify("What's got in?")));
    }

    #[test]
    fn modal_exchange_children_keep_selected_roles_form_and_original_span() {
        use dialogue::{Form, Goods, Payment};
        use super::super::{speech, Concept};

        let borrow = Form::Goods { action: Goods::Borrow { yours: true }, item: Some(Concept::Hammer), count: None };
        let borrow_meaning = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Borrow agent:n1 theme:n2 source:n4 | n1 En speaker | n2 En D Hammer of:n3 given | n3 En addressee | n4 En addressee";
        let pay_meaning = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 t:fut | n1 En speaker | n2 En addressee";
        for (input, child, name, form, meaning, embedded) in [
            ("Hi, may I borrow your hammer?", "may I borrow your hammer", "ask-loan", borrow.clone(), borrow_meaning, false),
            ("I wonder if I can borrow your hammer.", "if I can borrow your hammer", "ask-loan", borrow, borrow_meaning, true),
            ("Do you know whether I can pay later?", "whether I can pay later", "deferred-pay", Form::Payment(Payment::Later), pay_meaning, true),
            ("Hi, can I pay later?", "can I pay later", "deferred-pay", Form::Payment(Payment::Later), pay_meaning, false),
        ] {
            let turn = parse(input).unwrap_or_else(|| panic!("{input}"));
            let [question] = turn.questions.as_slice() else { panic!("{input}"); };
            let tree = &turn.parse.tree;
            let local = local_questions(tree, &classify(input), tree.kid(0, "first").unwrap()).unwrap().unwrap();
            assert_eq!(local, [(name.to_owned(), form.clone())]);
            assert_eq!(question.form, Some((name.to_owned(), form)));
            assert_eq!(turn.is_embedded(), embedded);
            assert_eq!(&input[question.span.0..question.span.1], child);
            assert_eq!(question.surface(input), Some(child));
            let reading = question.reading().expect("projected child");
            let (selected, lost) = speech::heard(reading);
            assert_eq!(reading.confidence, 80);
            assert!(lost.0.is_empty());
            assert_eq!(selected.canonical(), crate::mcl::Message::parse(meaning).unwrap().canonical());
        }
    }

    #[test]
    fn a_borrowed_pronoun_still_needs_listener_context() {
        use dialogue::{Form, Goods};

        let input = "I wonder if I can borrow it.";
        let turn = parse(input).unwrap();
        let [question] = turn.questions.as_slice() else { panic!("expected one child"); };
        assert_eq!(&input[question.span.0..question.span.1], "if I can borrow it");
        assert_eq!(question.surface(input), Some("Can I borrow it?"));
        assert!(question.reading().is_none());
        assert_eq!(question.form, Some(("ask-loan".to_owned(), Form::Goods {
            action: Goods::Borrow { yours: false }, item: None, count: None,
        })));
    }

    #[test]
    fn modal_exchange_forms_keep_ties_at_the_preferred_rank() {
        use dialogue::{Candidate, Form, Goods, Payment};
        use super::super::Concept;

        let parse = dialogue::candidates("Can I borrow your hammer?").into_iter().next().unwrap().parse;
        let borrow = Form::Goods { action: Goods::Borrow { yours: true }, item: Some(Concept::Hammer), count: None };
        let later = Form::Payment(Payment::Later);
        let mut higher = parse.clone();
        higher.penalty += 1;
        let candidates = vec![
            Candidate { form: borrow.clone(), parse: parse.clone() },
            Candidate { form: later.clone(), parse },
            Candidate { form: Form::Payment(Payment::Credit), parse: higher },
        ];
        let forms = preferred_forms(Some(candidates), |_| true).unwrap().unwrap();
        assert_eq!(forms.into_iter().map(|(_, form)| form).collect::<Vec<_>>(), [borrow, later]);
    }

    #[test]
    fn projected_proximity_and_modal_places_keep_the_selected_meanings() {
        use dialogue::{Form, Route};
        use super::super::{speech, Concept};

        for (direct, embedded, form, confidence, meaning) in [
            ("is the inn nearby", "whether the inn is nearby",
                Some(Form::Route { query: Route::Near, destination: Some(Concept::Inn) }), 80,
                "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 | n1 En D Inn given | n2 En D Near"),
            ("where can I eat", "where I can eat", Some(Form::Meal(None)), 80,
                "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Eat agent:n1 theme:n2 place:n3 | n1 En speaker | n2 En D Food | n3 En asked"),
            ("where can I sleep tonight", "where I can sleep tonight", None, 92,
                "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Sleep agent:n1 place:n2 time:n3 t:now | n1 En speaker | n2 En asked | n3 En D Today"),
        ] {
            let expected = crate::mcl::Message::parse(meaning).unwrap().canonical();
            for (input, child, indirect) in [
                (format!("Hi, {direct}?"), direct, false),
                (format!("Could you tell me {embedded}?"), embedded, true),
            ] {
                let turn = parse(&input).unwrap_or_else(|| panic!("{input}"));
                let [question] = turn.questions.as_slice() else { panic!("{input}"); };
                assert_eq!(turn.is_embedded(), indirect, "{input}");
                assert_eq!(&input[question.span.0..question.span.1], child);
                assert_eq!(question.surface(&input), Some(child));
                assert_eq!(question.form.as_ref().map(|(_, form)| form), form.as_ref());
                let reading = question.reading().expect("projected child");
                let (meaning, lost) = speech::heard(reading);
                assert_eq!(reading.confidence, confidence, "{input}");
                assert!(lost.0.is_empty(), "{input}: {lost:?}");
                assert_eq!(meaning.canonical(), expected, "{input}");
            }
        }
    }

    #[test]
    fn connector_metadata_drives_prediction_and_both_question_forms() {
        let changed = Composition::compile(&SPEC.replace("Connector := \"and\"", "Connector := \"plus\"")).unwrap();
        for (prefix, tail, construction) in [
            ("How old am I", "how old are you?", "coordinated-questions"),
            ("Can you tell me how old I am", "how old you are?", "indirect-questions"),
        ] {
            let question = |word| format!("{prefix} {word} {tail}");
            let result = expectations_with(&changed, prefix);
            assert!(result.paths.iter().any(|path| path.starts_with(construction) && path.ends_with("=\"plus\"")),
                "{prefix}: {result:?}");
            assert!(!result.terminals.iter().any(|t| t == "\"and\""), "{prefix}: {result:?}");
            assert!(!parses_with(&changed, &question("and")).iter().any(|t| t.questions.len() == 2));
            let turn = parses_with(&changed, &question("plus")).into_iter()
                .find(|t| t.name() == construction).unwrap();
            let agents: Vec<_> = turn.questions.iter().map(|question| {
                question.reading().unwrap().utt.content.as_ref().unwrap().agent.clone()
            }).collect();
            assert_eq!(agents, [super::super::Arg::Speaker, super::super::Arg::Addressee]);
        }
    }

    #[test]
    fn a_misspelled_child_label_is_a_configuration_error() {
        let invalid = SPEC.replace("Direct:second", "Direct:tail");
        assert!(Composition::compile(&invalid).err().unwrap().contains("coordinated-questions"));
    }

    #[test]
    fn projected_ages_keep_their_own_subject_and_original_span() {
        let input = "Can you tell me how old I am and how old you are?";
        let turn = parse(input).unwrap();
        for (question, text, agent) in [
            (&turn.questions[0], "how old I am", super::super::Arg::Speaker),
            (&turn.questions[1], "how old you are", super::super::Arg::Addressee),
        ] {
            assert_eq!(&input[question.span.0..question.span.1], text);
            let analysis = question.analysis().unwrap();
            let reading = &analysis.readings[0];
            assert_eq!(reading.utt.content.as_ref().unwrap().agent, agent);
            assert_eq!(reading.utt.act, super::super::Act::AskWh(super::super::Wh::HowMany));
        }
    }

    #[test]
    fn sleep_place_children_preserve_modality_and_the_source_range() {
        use crate::mcl::{Ent, Modality, Node, Role, Tense};
        for (input, local, modal) in [
            ("Hi, where can I sleep?", "where can I sleep", Modality::Can),
            ("Would you tell me where I can sleep?", "where I can sleep", Modality::Can),
            ("Hi, where may I sleep?", "where may I sleep", Modality::May),
            ("Could you tell me where I may sleep?", "where I may sleep", Modality::May),
        ] {
            let turn = parse(input).unwrap();
            let question = &turn.questions[0];
            assert_eq!(question.surface(input), Some(local));
            let reading = question.reading().expect("projected sleep question");
            let message = super::super::adapt::reading_to_mcl(reading).0;
            assert_eq!(message.act, crate::mcl::Act::AskWh);
            let Node::Ev { concept, roles, attrs } = &message.nodes[0] else { panic!("expected a sleep event"); };
            assert_eq!(*concept, super::super::Concept::Sleep.mcl());
            assert_eq!(attrs.tense, Some((Tense::Now, None)));
            assert_eq!(attrs.modality, modal);
            for (role, expected) in [(Role::Agent, Ent::Speaker), (Role::Place, Ent::Asked)] {
                let id = roles.iter().find(|(candidate, _)| *candidate == role).unwrap().1;
                assert_eq!(message.nodes[id.0 as usize], Node::En(expected));
            }
        }
    }

    #[test]
    fn clock_and_calendar_children_match_direct_roles_and_keep_original_spans() {
        for (input, local, direct) in [
            ("Hi, what time is it?", "what time is it", "What time is it?"),
            ("Please tell me what time it is.", "what time it is", "What time is it?"),
            ("Hi, what day is it?", "what day is it", "What day is it?"),
            ("Do you know what day it is?", "what day it is", "What day is it?"),
        ] {
            let turn = parse(input).unwrap();
            let question = &turn.questions[0];
            assert_eq!(question.surface(input), Some(local));
            let context = super::super::LanguageContext::everything();
            let direct = super::super::read::read_question(direct, &context).unwrap();
            assert_eq!(question.reading(), Some(&direct));
        }
    }

    #[test]
    fn location_is_projected_from_direct_and_embedded_tokens() {
        let want = super::super::moves::route(dialogue::Route::Location, super::super::Concept::Inn);
        for (input, local) in [
            ("Hi, where is the inn?", "where is the inn"),
            ("Do you know where the inn is?", "where the inn is"),
        ] {
            let turn = parse(input).unwrap();
            let question = &turn.questions[0];
            assert_eq!(&input[question.span.0..question.span.1], local);
            assert_eq!(question.form, Some(("locate-place".into(), dialogue::Form::Route {
                query: dialogue::Route::Location, destination: Some(super::super::Concept::Inn),
            })));
            assert_eq!(question.analysis().unwrap().readings, want.readings);
        }
    }

    #[test]
    fn an_opening_and_a_conjunction_keep_the_child_predictions() {
        for (prefix, suffix) in [
            ("Hi, how", "first.how-old.degree=\"old\""),
            ("Hi, how old", "first.how-old.x=COP"),
            ("How old are you and how old", "second.how-old.x=COP"),
            ("Can you tell me how old you", "first.aux=COP"),
            ("Can I borrow your", "ask-loan.goods.item=N"),
        ] {
            let found = expectations(prefix);
            assert!(found.paths.iter().any(|p| p.ends_with(suffix)), "{prefix}: {found:?}");
            assert!(!found.terminals.iter().any(|t| t == "\"and\""), "{prefix}: {found:?}");
        }
    }

    #[test]
    fn embedded_order_and_local_spans() {
        for (text, expected, embedded) in [
            (
                "Hi Wina, could you tell me how old you are and what you do?",
                &["how old you are", "what you do"][..],
                true,
            ),
            ("I wonder whether the well is nearby.", &["whether the well is nearby"], true),
            ("Can you tell me how much bread costs?", &["how much bread costs"], true),
            ("Do you know who lives here?", &["Who lives here?"], true),
            ("Hello! How old are you? Where do you work?", &["How old are you", "Where do you work"], false),
        ] {
            let g = parse(text).unwrap_or_else(|| panic!("{text}"));
            assert_eq!(g.is_embedded(), embedded, "{text}");
            assert_eq!(g.questions.iter().map(|q| q.surface(text).unwrap()).collect::<Vec<_>>(), expected, "{text}");
        }
        let s = "Hi Wina, could you tell me how old you are and what you do?";
        let g = parse(s).unwrap();
        assert_eq!(g.listener.as_deref(), Some("Wina"));
        assert!(g.questions.iter().all(|question| question.surface("").is_none()));
        assert_eq!(
            g.questions.iter().map(|q| &s[q.span.0..q.span.1]).collect::<Vec<_>>(),
            ["how old you are", "what you do"]
        );
    }

    #[test]
    fn occupation_children_keep_their_source_and_person_roles() {
        use crate::mcl::{Context, Ent, Node};
        use crate::plan::LanguagePort;

        let adapter = super::super::port::English::without_settings();
        for (person, agent) in [("you", Ent::Addressee), ("I", Ent::Speaker)] {
            let direct = format!("What do {person} do?");
            let reading = adapter.read_direct(&direct, &Context::default());
            let [candidate] = reading.candidates.as_slice() else { panic!("{direct}: {reading:?}"); };
            assert_eq!(candidate.source, 0..direct.len());
            assert!(candidate.meaning.nodes.contains(&Node::En(agent)));
            for (line, child) in [(format!("Hi, {direct}"), format!("What do {person} do")),
                (format!("Do you know what {person} do?"), format!("what {person} do"))] {
                let turn = parse(&line).unwrap_or_else(|| panic!("{line}"));
                let [question] = turn.questions.as_slice() else { panic!("{line}"); };
                assert_eq!(&line[question.span.0..question.span.1], child);
                let projected = super::super::speech::heard(question.reading().unwrap()).0;
                assert_eq!(projected, candidate.meaning, "{line}");
            }
        }
    }

    #[test]
    fn routine_place_children_keep_the_open_place_role_and_source() {
        use crate::mcl::{Context, Ent, Node, Role};
        use crate::plan::LanguagePort;

        let adapter = super::super::port::English::without_settings();
        for verb in ["work", "live", "sleep"] {
            let direct = format!("Where do you {verb}?");
            let child = format!("where you {verb}");
            let embedded = format!("Could you tell me {child}?");
            let result = adapter.read_direct(&direct, &Context::default());
            let [candidate] = result.candidates.as_slice() else { panic!("{direct}: {result:?}") };
            let graph = parse(&embedded).expect("an embedded routine place");
            let question = &graph.questions[0];
            assert_eq!(&embedded[question.span.0..question.span.1], child);
            let projected = super::super::speech::heard(question.reading().unwrap()).0;
            assert_eq!(projected, candidate.meaning);
            let Node::Ev { roles, .. } = &projected.nodes[0] else { panic!("{projected:?}") };
            assert!(roles.iter().any(|(role, id)| *role == Role::Place
                && projected.nodes[usize::from(id.0)] == Node::En(Ent::Asked)));
        }
    }

    #[test]
    fn kinship_children_preserve_the_source_and_relationship() {
        use crate::mcl::Context;
        use crate::plan::LanguagePort;

        let adapter = super::super::port::English::without_settings();
        for relation in ["family", "child"] {
            let direct = format!("Do you have a {relation}?");
            let reading = adapter.read_direct(&direct, &Context::default());
            let [candidate] = reading.candidates.as_slice() else { panic!("{direct}: {reading:?}"); };
            assert_eq!(candidate.source, 0..direct.len());
            for child in [format!("do you have a {relation}"), format!("whether you have a {relation}")] {
                let prefix = if child.starts_with("do") { "Hi, " } else { "Can you tell me " };
                let line = format!("{prefix}{child}?");
                let turn = parse(&line).unwrap_or_else(|| panic!("{line}"));
                let [question] = turn.questions.as_slice() else { panic!("{line}"); };
                assert_eq!(&line[question.span.0..question.span.1], child);
                let projected = super::super::speech::heard(question.reading().unwrap()).0;
                assert_eq!(projected, candidate.meaning, "{line}");
            }
        }
    }

    #[test]
    fn named_goods_children_keep_the_same_question_and_span() {
        use crate::mcl::Context;
        use crate::plan::LanguagePort;

        let adapter = super::super::port::English::without_settings();
        for (line, child, action) in [
            ("How many hammers do you have?", "how many hammers you have", dialogue::Goods::Stock),
            ("What do you charge for a hammer?", "how much a hammer costs", dialogue::Goods::Price),
        ] {
            let result = adapter.read_direct(line, &Context::default());
            let [candidate] = result.candidates.as_slice() else { panic!("{line}: {result:?}"); };
            assert_eq!(candidate.source, 0..line.len());
            let embedded = format!("Do you know {child}?");
            let turn = parse(&embedded).unwrap();
            let [question] = turn.questions.as_slice() else { panic!("{embedded}"); };
            assert_eq!(&embedded[question.span.0..question.span.1], child);
            assert!(matches!(question.form, Some((_, dialogue::Form::Goods {
                action: selected, item: Some(super::super::Concept::Hammer), count: None,
            })) if selected == action));
            assert_eq!(super::super::speech::heard(question.reading().unwrap()).0, candidate.meaning);
        }
    }

    #[test]
    fn a_conjunction_or_report_alone_cannot_open_another_question() {
        for text in [
            "Where are you and your brother?",
            "Hi, do you have bread and butter?",
            "He asked how old you are.",
            "If you have bread, I'll take two.",
            "Did you say \"How old are you?\"",
            "Can you tell me how old are you?",
            "Hi, how old are you and I'll take it.",
            "I don't know how old you are.",
        ] {
            assert!(parse(text).is_none(), "{text}");
        }
    }
}
