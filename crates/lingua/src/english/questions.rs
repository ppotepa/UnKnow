//! Questions about the families of events the town has evidence for (packet P32b, contracts/family-questions.md).
//!
//! The constructions of `constructions/questions-1.ron` stand for a kind of question each; the people, places and
//! goods stand in slots (`Ref`), and a template named by the construction's `means` says the message with the
//! slots put in. Another person or thing in a slot gives that person's message, never the listener's. This reader
//! is a fallback: the turn reader asks it only for a sentence no older reader read.
//!
//! Since round R2 each construction also carries its message as a recipe (docs/lingua.md 22.22, `questions/native.rs`):
//! with the native switch of `graph::bind` on, the recipe reads the line and the templates below are the older route.
//!
//! A slot is a pronoun of the talk ("you", "i", "me"), a name or a noun with its article. A noun of the lexicon
//! is a description of its concept, known when the article is "the", "this" or "that".

use std::cell::Cell;
use std::sync::OnceLock;

use grammar::{Grammar, Parse};

use super::attach::OPEN;
use super::dialogue;
use super::families::{self, Kind};
use super::morph::{self, Cat, Features, VForm};
use super::graph::{self, classes::{classify, Word}};
use super::lexicon;

mod native;
use crate::mcl::legend::{self, Class};
use crate::mcl::Message;

thread_local! {
    /// The grammar this thread reads with, when [`install`] gave one. It lives for the rest of the process (it is leaked), so
    /// that [`grammar`] keeps giving a `&'static Grammar`; a load is rare. The recipes of its constructions are compiled by
    /// `graph::bind::recipe`, which keeps a compiled recipe only while its construction has the same lines, so they follow it.
    static LOADED: Cell<Option<&'static Grammar>> = const { Cell::new(None) };
}

/// The grammar of the family questions this thread reads with: the loaded one, else the compiled-in one (`questions.txt`
/// of the package, as the build writes it).
fn grammar() -> &'static Grammar {
    if let Some(g) = LOADED.with(Cell::get) {
        return g;
    }
    static G: OnceLock<Grammar> = OnceLock::new();
    G.get_or_init(|| Grammar::compile(include_str!(concat!(env!("OUT_DIR"), "/en/questions.txt"))).expect("checked English family questions"))
}

/// Whether the family-question grammar is written with the word.
pub(super) fn grammar_has_word(word: &str) -> bool {
    grammar().has_literal(word)
}

/// A question grammar text compiled, with the recipe of every construction checked, ready for [`install`]; nothing
/// changes on the thread.
pub(super) fn prepare(text: &str) -> Result<Grammar, String> {
    let g = Grammar::compile(text)?;
    graph::bind::check(&g)?;
    Ok(g)
}

/// Makes the grammar the one this thread reads with; none gives back the compiled-in one.
pub(super) fn install(g: Option<Grammar>) {
    LOADED.with(|l| l.set(g.map(|g| &*Box::leak(Box::new(g)))));
}

/// What a slot must be for the template.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Need {
    Any,
    Place,
}

/// A template: its key (the `means` of a construction), the act, the nodes with the slots `{a}`, `{b}`, `{g}`
/// and `{r}` (entities), `{t}` (the tense of the auxiliary) and `{q}` (the quality of a state), and what the slot `g` must be.
struct Template {
    key: &'static str,
    act: &'static str,
    nodes: &'static str,
    goal: Need,
}

const fn t(key: &'static str, act: &'static str, nodes: &'static str) -> Template {
    Template { key, act, nodes, goal: Need::Any }
}

const TEMPLATES: &[Template] = &[
    // FAMILY movement and perception
    t("go-where", "AskWh", "n0 Ev Go agent:n1 goal:n2 t:{t} a:ong | n1 {a} | n2 En asked"),
    t("go-where-next", "AskWh", "n0 Ev Go agent:n1 goal:n2 t:fut a:ong | n1 {a} | n2 En asked"),
    Template { key: "go-to", act: "AskIf", nodes: "n0 Ev Go agent:n1 goal:n2 t:{t} a:ong | n1 {a} | n2 {g}", goal: Need::Place },
    t("see-where", "AskWh", "n0 Ev See agent:n1 theme:n2 place:n3 t:past | n1 {a} | n2 {b} | n3 En asked"),
    t("be-here", "AskIf", "n0 Ev Be theme:n1 place:n2 t:{t} a:state | n1 {b} | n2 En D Place given"),
    t("can-see-from", "AskIf", "n0 Ev See agent:n1 theme:n2 place:n3 m:can | n1 {a} | n2 {b} | n3 En D Place given"),
    t("can-reach", "AskIf", "n0 Ev Take agent:n1 theme:n2 m:can | n1 {a} | n2 {b}"),
    t("open-state", "AskIf", "n0 Op Not n1 | n1 Ev Be theme:n2 quality:n3 t:{t} a:state | n2 {b} | n3 En D Shut"),
    // FAMILY obligations and holdings
    t("owe-any", "AskIf", "n0 Ev Owe agent:n1 recipient:n2 theme:n3 t:now a:state | n1 {a} | n2 {b} | n3 En D Thing"),
    t("owe-what", "AskWh", "n0 Ev Owe agent:n1 recipient:n2 theme:n3 t:now a:state | n1 {a} | n2 {b} | n3 En asked"),
    t("give-back-when", "AskWh", "n0 Ev Give agent:n1 theme:n2 recipient:n3 time:n4 t:fut m:must | n1 {a} | n2 {b} | n3 En unknown | n4 En asked"),
    t("keep-promise", "AskIf", "n0 Op Not n1 | n1 Ev BreakPromise agent:n2 recipient:n3 topic:n4 t:past | n2 {a} | n3 En unknown | n4 Nx 0+0"),
    t("carrying", "AskWh", "n0 Ev Have agent:n1 theme:n2 t:now a:ong | n1 {a} | n2 En asked"),
    // FAMILY making and care
    t("making", "AskWh", "n0 Ev Make agent:n1 theme:n2 t:now a:ong | n1 {a} | n2 En asked"),
    t("working-on", "AskWh", "n0 Ev Labour agent:n1 theme:n2 t:now a:ong | n1 {a} | n2 En asked"),
    t("can-make", "AskIf", "n0 Ev Make agent:n1 theme:n2 m:can | n1 {a} | n2 {b}"),
    t("need-to-make", "AskWh", "n0 Ev Make agent:n1 theme:n2 source:n3 m:must | n1 {a} | n2 {b} | n3 En asked"),
    t("make-anything", "AskIf", "n0 Ev Make agent:n1 theme:n2 time:n3 t:past | n1 {a} | n2 En D Thing | n3 En D Today"),
    t("state", "AskIf", "n0 Ev Be theme:n1 quality:n2 t:{t} a:state | n1 {a} | n2 En D {q}"),
    t("last-eat", "AskWh", "n0 Ev Eat agent:n1 theme:n2 time:n3 t:past | n1 {a} | n2 En unknown | n3 En asked"),
    t("look-after", "AskWh", "n0 Ev Aid agent:n1 recipient:n2 t:now a:hab | n1 {a} | n2 En asked"),
    // FAMILY common work and tasks
    t("being-built", "AskWh", "n0 Ev Build agent:n1 theme:n2 t:now a:ong | n1 En unknown | n2 En asked"),
    t("who-working", "AskWh", "n0 Ev Labour agent:n1 theme:n2 t:now a:ong | n1 En asked | n2 {b}"),
    t("still-need", "AskWh", "n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 {a} | n2 En asked"),
    t("helping-with", "AskIf", "n0 Ev Aid agent:n1 recipient:n2 place:n3 t:now a:ong | n1 {a} | n2 En unknown | n3 {b}"),
    t("gave-order", "AskWh", "n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En asked | n2 En unknown | n3 En D Job given"),
    t("when-done", "AskWh", "n0 Ev Do agent:n1 theme:n2 time:n3 t:fut m:must | n1 En unknown | n2 En D Thing given | n3 En asked"),
    // FAMILY people, talk and leaving
    t("trust", "AskIf", "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 {a} | n2 En D Trust of:n3 | n3 {b}"),
    t("have-to-go", "AskIf", "n0 Ev Go agent:n1 goal:n2 t:now m:must | n1 {a} | n2 En unknown"),
    t("talking-to", "AskWh", "n0 Ev Talk agent:n1 recipient:n2 t:{t} a:ong | n1 {a} | n2 En asked"),
    // FAMILY ways and suppositions
    t("conditional-delivery", "AskIf", "n0 Op If.unlikely n1 n2 | n1 Ev Buy agent:n3 theme:n4 | n2 Ev Bring agent:n5 theme:n4 goal:n6 | n3 {a} | n4 En unknown | n5 {b} | n6 En unknown"),
    t("conditional-goods", "AskIf", "n0 Op If.unlikely n1 n2 | n1 Ev Buy agent:n3 theme:n4 | n2 Ev Bring agent:n5 theme:n4 goal:n6 | n3 {a} | n4 {g} | n5 {b} | n6 En unknown"),
    t(
        "what-if-sold",
        "AskWh",
        "n0 Op If.open n1 n2 | n1 Ev Sell agent:n3 theme:n4 recipient:n5 | n2 Ev Happen topic:n6 t:fut | n3 {a} | n4 {g} | n5 {r} | n6 En asked",
    ),
];

/// The names of a message being built, in the order they were first used.
#[derive(Default)]
struct Names(Vec<String>);

/// The entity a slot of words stands for, as the text of its node, and what it is.
fn entity(words: &[Word], names: &mut Names) -> Option<(String, Option<Class>)> {
    let spelled: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    match spelled.as_slice() {
        ["you"] => return Some(("En addressee".into(), None)),
        ["i"] | ["me"] => return Some(("En speaker".into(), None)),
        ["anyone"] | ["someone"] | ["somebody"] => return Some(("En D Person".into(), Some(Class::Person))),
        _ => {}
    }
    if let [only] = words {
        if lexicon::lookup(&only.text).noun.is_none() && only.cap {
            let name = only.orig.clone();
            if !crate::mcl::good_name(&name) {
                return None;
            }
            let k = names.0.iter().position(|n| *n == name).unwrap_or_else(|| {
                names.0.push(name);
                names.0.len() - 1
            });
            return Some((format!("En name:{k}"), Some(Class::Person)));
        }
    }
    let (last, before) = words.split_last()?;
    let (concept, _) = lexicon::lookup(&last.text).noun?;
    let concept = concept.mcl();
    let class = legend::get(concept)?.class;
    let given = match before {
        [] => false,
        [article] => matches!(article.text.as_str(), "the" | "this" | "that"),
        _ => return None,
    };
    Some((format!("En D {}{}", legend::name_of(concept), if given { " given" } else { "" }), Some(class)))
}

/// The message a parse says, or none when a slot cannot be what the template needs.
fn message_of(spec: &str, parse: &Parse, words: &[Word]) -> Option<Message> {
    let template = TEMPLATES.iter().find(|template| template.key == spec)?;
    let tree = &parse.tree;
    let span = |label: &str| {
        let node = &tree.nodes[tree.find(label)?];
        words.get(node.from..node.to)
    };
    let mut names = Names::default();
    let mut nodes = template.nodes.to_string();
    for (label, slot) in [("a", "{a}"), ("b", "{b}"), ("g", "{g}"), ("r", "{r}")] {
        if !nodes.contains(slot) {
            continue;
        }
        let (text, class) = entity(span(label)?, &mut names)?;
        if label == "g" && template.goal == Need::Place && class != Some(Class::Place) {
            return None;
        }
        nodes = nodes.replace(slot, &text);
    }
    if nodes.contains("{t}") {
        let past = span("x").is_some_and(|w| w.iter().any(|w| matches!(w.text.as_str(), "was" | "were")));
        nodes = nodes.replace("{t}", if past { "past" } else { "now" });
    }
    if nodes.contains("{q}") {
        let word = span("q")?.first()?.text.clone();
        let mut chars = word.chars();
        let name: String = chars.next()?.to_uppercase().chain(chars).collect();
        if legend::get(legend::concept(&name)?)?.class != Class::Quality {
            return None;
        }
        nodes = nodes.replace("{q}", &name);
    }
    let names_part = if names.0.is_empty() { String::new() } else { format!(" | names {}", names.0.join(",")) };
    let text = format!("mcl1 {} sp:speaker ad:addressee c:DontKnow s:None | {nodes}{names_part}", template.act);
    let message = Message::parse(&text).ok()?.canonical();
    message.validate().ok()?;
    Some(message)
}

/// A message a sentence may mean, and the bytes of the words it leaves out because the table declares them and no
/// message can say them.
pub(super) struct Said {
    pub message: Message,
    pub unsaid: Vec<(usize, usize)>,
}

fn kind_of(class: Option<Class>) -> Option<Kind> {
    match class? {
        Class::Person => Some(Kind::Person),
        Class::Place => Some(Kind::Place),
        Class::Animal => Some(Kind::Animal),
        Class::Thing | Class::Material => Some(Kind::Goods),
        _ => None,
    }
}

/// The messages of a question over a verb of the family Conflict (`fam-*`): the roles are those of the verb's
/// signature, the role of a preposition is the table's. A preposition the table cannot say is left out and named.
fn family_messages(spec: &str, parse: &Parse, words: &[Word]) -> Vec<Said> {
    let tree = &parse.tree;
    let span = |label: &str| {
        let node = &tree.nodes[tree.find(label)?];
        words.get(node.from..node.to)
    };
    let Some(verb) = span("v").and_then(|w| w.first()) else { return Vec::new() };
    let table = families::families();
    let past = matches!(spec, "fam-who-subject" | "fam-passive");
    // the lemma the spelling is a form of, in the form the construction needs, whose view is of the family Conflict
    let Some((view, concept)) = morph::analyse(&verb.text).into_iter().find_map(|reading| {
        let right = match reading.features {
            Features::Verb(VForm::Base) => !past,
            Features::Verb(VForm::Past | VForm::Participle) => past,
            _ => false,
        };
        let view = table.view_of(reading.lemma).filter(|_| right && reading.cat == Cat::Verb)?;
        (table.family_name(view) == "Conflict").then(|| (view, table.concept(view)))
    }) else {
        return Vec::new();
    };
    let (agent, object) = (crate::mcl::Role::Agent, crate::mcl::Role::Patient);
    if table.carried(view, agent).is_none() || table.carried(view, object).is_none() {
        return Vec::new();
    };
    let mut names = Names::default();
    let mut entity_of = |label: &str| span(label).and_then(|w| entity(w, &mut names));
    let (mut a, mut b) = (None, None);
    let tense = match spec {
        "fam-passive" => {
            if span("x").is_some_and(|w| w.iter().any(|w| matches!(w.text.as_str(), "was" | "were"))) { "past" } else { "now" }
        }
        _ => "past",
    };
    let act = match spec {
        "fam-who-subject" | "fam-who-object" => "AskWh",
        _ => "AskIf",
    };
    if spec != "fam-who-subject" && spec != "fam-passive" {
        a = entity_of("a");
        if a.is_none() {
            return Vec::new();
        }
    }
    if spec != "fam-who-object" {
        b = entity_of("b");
        if b.is_none() {
            return Vec::new();
        }
    }
    let (agent_node, object_node) = match spec {
        "fam-who-subject" => ("En asked".to_string(), b.clone().map(|e| e.0)),
        "fam-who-object" => (a.clone().map(|e| e.0).unwrap_or_default(), Some("En asked".to_string())),
        "fam-passive" => ("En unknown".to_string(), b.clone().map(|e| e.0)),
        _ => (a.clone().map(|e| e.0).unwrap_or_default(), b.clone().map(|e| e.0)),
    };
    let Some(object_node) = object_node else { return Vec::new() };
    let name = legend::name_of(concept);
    let build = |names: &Names, extra: Option<(crate::mcl::Role, &str)>, object_node: &str| -> Option<Message> {
        let extra_role = extra.map(|(r, _)| format!(" {}:n3", r.name())).unwrap_or_default();
        let extra_node = extra.map(|(_, n)| format!(" | n3 {n}")).unwrap_or_default();
        let names_part = if names.0.is_empty() { String::new() } else { format!(" | names {}", names.0.join(",")) };
        let text = format!(
            "mcl1 {act} sp:speaker ad:addressee c:DontKnow s:None | n0 Ev {name} {}:n1 {}:n2{extra_role} t:{tense} | n1 {agent_node} | n2 {object_node}{extra_node}{names_part}",
            agent.name(),
            object.name()
        );
        let message = Message::parse(&text).ok()?.canonical();
        message.validate().ok()?;
        Some(message)
    };
    let mut out: Vec<Said> = Vec::new();
    let mut push = |said: Said| {
        if !out.iter().any(|o| o.message == said.message) {
            out.push(said);
        }
    };
    if spec != "fam-did-prep" {
        if let Some(message) = build(&names, None, &object_node) {
            push(Said { message, unsaid: Vec::new() });
        }
        return out;
    }
    // a preposition and its phrase: the table says the role, or the readings of an open preposition
    let (Some(prep), Some((b_node, b_class))) = (span("p").and_then(|w| w.first()), b.clone()) else { return Vec::new() };
    let phrase = (prep.span.0, span("b").and_then(|w| w.last()).map_or(prep.span.1, |w| w.span.1));
    let Some(kind) = kind_of(b_class) else { return Vec::new() };
    let ways: Vec<&str> = if table.role_of(view, &prep.text, kind).is_some() {
        vec![prep.text.as_str()]
    } else {
        match OPEN.iter().find(|(p, _)| *p == prep.text) {
            Some((_, ways)) if ways.iter().all(|w| table.role_of(view, w, kind).is_some()) => ways.to_vec(),
            _ => return Vec::new(),
        }
    };
    for way in ways {
        let Some(attachment) = table.role_of(view, way, kind) else { continue };
        let carried = if attachment.projectable { table.carrier(view, attachment.role) } else { None };
        let said = match carried {
            Some(role) if role == object => build(&names, None, &b_node).map(|message| Said { message, unsaid: Vec::new() }),
            Some(role) if role != agent => build(&names, Some((role, b_node.as_str())), "En unknown").map(|message| Said { message, unsaid: Vec::new() }),
            _ => None,
        };
        match said {
            Some(said) => push(said),
            None => {
                // the table declares it and no message can say it: the object stays open, the phrase is named
                if let Some(message) = build(&names, None, "En unknown") {
                    push(Said { message, unsaid: vec![phrase] });
                }
            }
        }
    }
    out
}

/// The messages a sentence may mean as a question of the families, the same rank apart; none when it is none.
pub(super) fn read(text: &str) -> Vec<Said> {
    let text = text.trim();
    let words = classify(text);
    if words.len() > graph::MAX_WORDS + 1 || !dialogue::single_turn(text, &words) {
        return Vec::new();
    }
    let g = grammar();
    let parses = graph::parse_noted(g, &words, &graph::tokens(g, &words)).outcome.parses;
    let Some(best) = parses.iter().map(|p| p.penalty).min() else { return Vec::new() };
    let mut out: Vec<Said> = Vec::new();
    for parse in parses.iter().filter(|p| p.penalty == best) {
        let means = &g.constructions()[parse.construction].means;
        // The recipe of the construction, when it has one and the native switch is on; else the template of `means`.
        let found = if let Some(found) = native::said(g, parse, &words) {
            found
        } else if means.starts_with("fam-") {
            family_messages(means, parse, &words)
        } else {
            message_of(means, parse, &words).map(|message| Said { message, unsaid: Vec::new() }).into_iter().collect()
        };
        for said in found {
            if !out.iter().any(|o| o.message == said.message) {
                out.push(said);
            }
        }
    }
    out
}
