//! The graph of the world's concepts as the last resort of the reader and as a word of the writer
//! (`CONCEPTS/docs/WIRING.md`, steps C5 and C6).
//!
//! The reader asks the graph only after every reader it has failed, and only with the switch on
//! ([`set_worldgraph`], off by default, per thread as the switch of the clause reader is): a noun the
//! dictionary lacks is looked up in the lexicon of the graph, a phrase that names nothing goes to
//! `Graph::understand` and `Graph::verdict`. An entry that has a name in the legend is never an
//! `Ent::Entry` (one meaning, one form): it is read as the description of its legend concept, or not at
//! all. The writer says an `Ent::Entry` with its word, or, for a speaker who lacks the word, with
//! `Graph::describe`; who lacks it is a pure function of the speaker's [`Wording`] and the entry.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use super::constructions::Gap;
use super::plan::{Det, NounGroup, NounHead, Number};
use super::sequence::{Alternative, Choice, Feature, Message as SeqMessage, Sequence};
use super::{Act, Analysis, Arg, Certainty, Concept, Content, Frame, Reading, Utterance};
use crate::mcl::legend::{self, Class};
use crate::mcl::{self, Attrs, Ent, Node, NodeId as MNodeId, Role as MRole};
use worldgraph::lexicon::Pos;
use worldgraph::understand::Verdict;
use worldgraph::{Graph, NodeId};

/// What the speaker brings to the choice of saying a word or what it means: the interest in the
/// concept's domain (0 to 100), whether the speaker is old, and a seed (the world's seed mixed with the
/// speaker's number) from which the draw for each entry is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wording {
    pub interest: u8,
    pub old: bool,
    pub seed: u32,
}

/// What a whole phrase made of the graph: an entity to take, a question to ask back, or nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phrase {
    Take(Ent),
    /// "Do you mean a baker or a miller?"
    Ask(String),
    Unknown,
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static WORDING: Cell<Option<Wording>> = const { Cell::new(None) };
    static ASKED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The switch of the graph as the last reader (this thread): off by default, and with it off the readers are as they were.
pub fn set_worldgraph(on: bool) {
    ON.with(|c| c.set(on));
}

/// Whether the graph is the last reader (it is not, by default).
pub fn worldgraph_enabled() -> bool {
    ON.with(|c| c.get())
}

/// Sets, for this thread, who is speaking when an `Ent::Entry` is said; `None` is a speaker who has every word.
pub fn set_wording(w: Option<Wording>) {
    WORDING.with(|c| c.set(w));
}

/// The question the reader would have asked back, "Do you mean X or Y?", taken: it is asked once.
pub fn take_question() -> Option<String> {
    ASKED.with(|c| c.borrow_mut().take())
}

/// How an entry is said as a thing the message names: the description of its legend concept when it has a name there,
/// otherwise `Ent::Entry`.
fn ent_of(g: &Graph, n: NodeId) -> Option<Ent> {
    if let Some(c) = g.names_of("legend", n).find_map(legend::concept) {
        let ok = legend::get(c).is_some_and(|e| e.class != Class::Event);
        return ok.then_some(Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given: false });
    }
    Some(Ent::Entry(g.key_of(n)))
}

/// The words of an entry to ask about: its noun with an article, or what it is.
fn wording_of(g: &Graph, n: NodeId) -> String {
    match g.words.noun(n) {
        Some(l) if l.mass => l.lemma.clone(),
        Some(l) => worldgraph::describe::art(&l.lemma),
        None => g.describe(n, 1, &[]),
    }
}

/// Whether a word the graph does not know is written with a capital in the line, as a name ("Mira") or "I" with its
/// contraction ("I'm"): a name is not a word to explain, so it does not make a line one to ask a guess about.
fn written_as_name(text: &str, word: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'')).any(|t| t.starts_with(char::is_uppercase) && t.to_lowercase() == word)
}

/// What the graph made of a phrase before it is worded: the entities to take or to ask about.
enum Guess {
    Take(Ent),
    Ask(String, Vec<Ent>),
    Unknown,
}

/// Below this score an unsure guess is not offered: between `LEAST` (150) and `SURE` (520) of the graph, not yet measured.
const FAR_GUESS: u32 = 335;

fn judge(text: &str) -> Guess {
    if !worldgraph_enabled() {
        return Guess::Unknown;
    }
    let g = worldgraph::graph();
    let ents = |ns: &[NodeId]| ns.iter().filter_map(|&n| ent_of(g, n)).collect::<Vec<_>>();
    let u = g.understand(text);
    // A line with no word to explain is not asked about a guess: "I trade in salt." is not "Do you mean ham?", and a tie
    // between known words is no question. Only a word the graph does not know is asked about.
    let no_word_to_explain = u.unknown.iter().all(|w| written_as_name(text, w));
    match g.verdict(&u) {
        Verdict::Understood(n) => ent_of(g, n).map_or(Guess::Unknown, Guess::Take),
        Verdict::Unsure(_) | Verdict::Ambiguous(..) if no_word_to_explain => Guess::Unknown,
        // A guess far from sure is not offered as another concept ("Do you mean ham?"); the word is asked about (decision 307).
        Verdict::Unsure(_) if u.res.first().is_some_and(|h| h.score < FAR_GUESS) => Guess::Unknown,
        Verdict::Unsure(n) => Guess::Ask(format!("Do you mean {}?", wording_of(g, n)), ents(&[n])),
        Verdict::Ambiguous(a, b) => Guess::Ask(format!("Do you mean {} or {}?", wording_of(g, a), wording_of(g, b)), ents(&[a, b])),
        Verdict::Unknown => Guess::Unknown,
    }
}

/// What the graph makes of a whole phrase: the best reading when it is sure, a question when it is not or when two readings are close.
pub fn phrase(text: &str) -> Phrase {
    match judge(text) {
        Guess::Take(e) => Phrase::Take(e),
        Guess::Ask(q, _) => Phrase::Ask(q),
        Guess::Unknown => Phrase::Unknown,
    }
}

/// The guess at the words of one noun group (articles and numbers already taken off): a noun of the lexicon of the graph, or, for
/// two words or more, the phrase understood.
fn guess_noun(words: &[String]) -> Guess {
    if !worldgraph_enabled() || words.is_empty() {
        return Guess::Unknown;
    }
    let g = worldgraph::graph();
    let form = words.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join(" ");
    let noun = g.words.find(&form).iter().find(|h| h.whole && g.words.lexeme(h.lexeme).pos == Pos::Noun);
    if let Some(h) = noun {
        return ent_of(g, g.words.lexeme(h.lexeme).concept).map_or(Guess::Unknown, Guess::Take);
    }
    if words.len() < 2 {
        return Guess::Unknown;
    }
    // A phrase with a word of the grammar in it ("days ago", "goods two days ago") is no name of one thing, and the graph is
    // asked about the name of a thing only.
    if words.iter().any(|w| is_function_word(&w.to_lowercase())) {
        return Guess::Unknown;
    }
    // as written, so that a capital still shows a name
    judge(&words.join(" "))
}

/// Whether a spelling is a noun of an entry of the world's files (with the switch on): such a word is read as the entry, before
/// any table that knows it only by its class.
pub(super) fn entry_noun(word: &str) -> bool {
    worldgraph_enabled() && {
        let g = worldgraph::graph();
        g.words.find(word).iter().any(|h| h.whole && g.words.lexeme(h.lexeme).pos == Pos::Noun)
    }
}

/// The line with a noun of the world's files said as the composer says an entry: in the singular, with any of the articles or
/// none. An entry keeps neither the number nor the article of the words ("Do you like cats?", "I like the cat."), so a
/// reading of such a line is compared with these.
/// They are built once for a line: every frame of every clause of it asks.
pub(super) fn entry_wordings(line: &str) -> Rc<Vec<String>> {
    if !worldgraph_enabled() || !ENTRIES_OPEN.with(Cell::get) {
        return Rc::default();
    }
    if let Some(known) = WORDINGS.with(|c| c.borrow().get(line).cloned()) {
        return known;
    }
    let made = Rc::new(wordings_of(line));
    WORDINGS.with(|c| {
        let mut c = c.borrow_mut();
        // a few lines and their spellings are in hand at a time
        if c.len() >= 64 {
            c.clear();
        }
        c.insert(line.to_string(), Rc::clone(&made));
    });
    made
}

/// Whether the wordings of entries are compared now.
pub(super) fn entries_open() -> bool {
    ENTRIES_OPEN.with(Cell::get)
}

/// Reads with the wordings of entries compared or not. They are for a line with a word the older parser left unread: a line it
/// read whole keeps its article and number, which an entry does not hold.
pub(super) fn with_entries<T>(open: bool, read: impl FnOnce() -> T) -> T {
    let before = ENTRIES_OPEN.with(|c| c.replace(open));
    let out = read();
    ENTRIES_OPEN.with(|c| c.set(before));
    out
}

thread_local! {
    static ENTRIES_OPEN: Cell<bool> = const { Cell::new(false) };
    static WORDINGS: RefCell<BTreeMap<String, Rc<Vec<String>>>> = RefCell::default();
}

fn wordings_of(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let words: Vec<&str> = line.split(' ').collect();
    for (i, word) in words.iter().enumerate() {
        let bare = word.trim_matches(|c: char| !c.is_alphabetic());
        let low = bare.to_lowercase();
        // a word the lexicon gives a concept is read and said by it, not as an entry
        if bare.is_empty() || is_function_word(&low) || super::lexicon::lookup(&low).noun.is_some() {
            continue;
        }
        let Some(a) = entry_nouns(&low).into_iter().next() else { continue };
        // a determiner of the function data, but not the one that also answers a question ("no")
        let article = i > 0 && {
            let before = super::graph::classes::classify(words[i - 1]);
            before.first().is_some_and(|w| super::graph::classes::has(w, "DET") && !super::graph::classes::has(w, "YES"))
        };
        let start = if article { i - 1 } else { i };
        // the word of the entry itself may be another ("music" is an entry said "song")
        let g = worldgraph::graph();
        let own = g.words.find(&low).iter().filter(|h| h.whole).find_map(|h| g.words.noun(g.words.lexeme(h.lexeme).concept)).map(|l| l.lemma.as_str());
        let lemmas = std::iter::once(a.lemma).chain(own.filter(|o| *o != a.lemma));
        for (det, lemma) in lemmas.flat_map(|l| ["a ", "an ", "", "the "].map(|d| (d, l))) {
            let said = word.replacen(bare, &format!("{det}{lemma}"), 1);
            let line = words[..start].iter().copied().chain(std::iter::once(said.as_str())).chain(words[i + 1..].iter().copied()).collect::<Vec<_>>().join(" ");
            let mut chars = line.chars();
            out.push(chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default());
        }
    }
    out
}

/// Whether the function data gives a word a class of its own ("will" is a modal): such a word is never shadowed by a noun of the
/// world's files.
fn is_function_word(word: &str) -> bool {
    super::lexicon::is_function(word) || super::graph::classes::rows().iter().any(|r| r.word == word && r.class != "VOBJ")
}

/// The readings of a spelling that the lexicon lacks and a noun of an entry of the world's files has (with the switch on), as
/// the lexicon would give them: its lemma, and whether the spelling is the singular or the plural. A noun of several words
/// is not one word of a line and is left out. With these a word of the world is a noun to the segmenter and the chart, and
/// is read as its entry (`worldread::read_noun`) where the lexicon gives no concept.
pub(super) fn entry_nouns(word: &str) -> Vec<super::morph::Analysis> {
    use super::morph::{Analysis, Cat, Features, NForm};
    use worldgraph::lexicon::Form;
    if !worldgraph_enabled() || is_function_word(word) {
        return Vec::new();
    }
    let g = worldgraph::graph();
    let mut out: Vec<Analysis> = Vec::new();
    for h in g.words.find(word).iter().filter(|h| h.whole) {
        let l = g.words.lexeme(h.lexeme);
        if l.pos != Pos::Noun || l.local || l.lemma.contains(' ') {
            continue;
        }
        let form = if h.form == Form::Plural && !l.plural_only { NForm::Plural } else { NForm::Singular };
        let a = Analysis { lemma: l.lemma.as_str(), cat: Cat::Noun, features: Features::Noun(form) };
        if !out.contains(&a) {
            out.push(a);
        }
    }
    out
}

/// The reader's last resort for the words of one noun group: the entity taken. A question the graph would ask back is kept
/// for [`take_question`].
pub(super) fn read_noun(words: &[String]) -> Option<Ent> {
    // a question kept from an earlier line is not this line's
    ASKED.with(|c| *c.borrow_mut() = None);
    match guess_noun(words) {
        Guess::Take(e) => Some(e),
        Guess::Ask(q, _) => {
            ASKED.with(|c| *c.borrow_mut() = Some(q));
            None
        }
        Guess::Unknown => None,
    }
}

/// The reading of "I am speaking of X": a line that names a thing and says nothing else is that. With `asked` (the noun group ends
/// in a question mark: "A helmet?") it is the question whether the listener speaks of it, not a statement of the speaker's.
fn talk_reading(e: Ent, asked: bool) -> Option<Reading> {
    let (who, arg, act) = if asked { (Ent::Addressee, Arg::Addressee, (mcl::Act::AskIf, Act::AskIf)) } else { (Ent::Speaker, Arg::Speaker, (mcl::Act::Assert, Act::Assert)) };
    let nodes = vec![
        Node::Ev { concept: legend::concept("Talk")?, roles: vec![(MRole::Agent, MNodeId(1)), (MRole::Topic, MNodeId(2))], attrs: Attrs::NONE },
        Node::En(who),
        Node::En(e),
    ];
    let m = mcl::Message { act: act.0, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: mcl::Certainty::Sure, source: mcl::Source::None, nodes, names: Vec::new() }.canonical();
    m.validate().ok()?;
    let mut content = Content::new(Concept::Talk);
    content.agent = arg;
    content.frame = Some(Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: Some(Box::new(m)) });
    Some(Reading { utt: Utterance { act: act.1, content: Some(content), cue: None }, confidence: 60, certainty: Certainty::Sure })
}

/// Whether a line is a noun group or a description by the classes the reader gives its words: up to a relative word ("someone who
/// ...") no pronoun, no question word, no auxiliary or copula, no "there", no "not" and no word that can only be a verb. A line
/// with any of these is a clause of the speaker's own, and the graph's guess at what it names is not a reading of it.
fn is_noun_group(text: &str) -> bool {
    use super::graph::classes::{classify, has};
    let words = classify(text);
    const RELATIVE: [&str; 5] = word_list!(WORLDREAD_RELATIVE);
    let relative = |w: &super::graph::classes::Word| RELATIVE.contains(&w.text.as_str());
    for (i, w) in words.iter().enumerate() {
        if relative(w) && i > 0 {
            return true;
        }
        // "someone who ...": a pronoun that a relative word follows is the head of a description
        if has(w, "PRON") && words.get(i + 1).is_some_and(relative) {
            continue;
        }
        let clause_word = ["PRON", "WH", "COP", "DO", "HAVE", "MOD", "THERE", "NOT"].iter().any(|c| has(w, c));
        let only_verb = w.cls.iter().any(|c| c.class == "V" && c.feats.contains(&"fin")) && !has(w, "N") && !has(w, "ADJ");
        if clause_word || only_verb {
            return false;
        }
    }
    true
}

/// Whether a whole line is a description of a thing and not a sentence or a question: a question ("Fancy a drink?") and a
/// clause of its own ("A crossbow is a kind of bow.") are the speaker's words about something, and a guess at the meaning of
/// one of their words from what the word looks like or hints at is not a reading of them. Such a line is taken by the graph
/// only when the graph is sure of it, never asked about.
fn describes(text: &str, words: &[String]) -> bool {
    if text.trim_end().ends_with('?') {
        return false;
    }
    let mut after_relative = false;
    for w in words {
        match w.to_lowercase().as_str() {
            "that" | "who" | "whom" | "which" | "whose" => after_relative = true,
            "is" | "are" | "was" | "were" | "am" if !after_relative => return false,
            _ => {}
        }
    }
    true
}

/// A whole line that every reader left unread, read by the graph (the last step of `read::analyze_line`): what it names is
/// taken (the second of the pair is false), or the question "Do you mean X or Y?" is put as a tie that the repair asks about
/// (true). None when the switch is off or the graph makes nothing of it.
pub(super) fn whole_line(text: &str) -> Option<(Analysis, bool)> {
    if !worldgraph_enabled() {
        return None;
    }
    let line = text.trim().trim_end_matches(['.', '?', '!']).trim();
    let mut words: Vec<String> = line.split_whitespace().map(str::to_string).collect();
    if words.len() > 1 && matches!(words[0].to_lowercase().as_str(), "a" | "an" | "the" | "some") {
        words.remove(0);
    }
    if !is_noun_group(line) {
        return None;
    }
    let asked = text.trim_end().ends_with('?');
    match guess_noun(&words) {
        Guess::Take(e) => Some((Analysis::from_reading(talk_reading(e, asked)?), false)),
        Guess::Ask(..) if !describes(text, &words) => None,
        Guess::Ask(question, ents) => {
            let readings: Vec<Reading> = ents.into_iter().filter_map(|e| talk_reading(e, false)).collect();
            let first = readings.first()?.clone();
            let span = (0, text.len());
            let alternatives = readings.into_iter().map(|reading| Alternative { reading, feature: Feature::Sense { word: span, verb: false }, score: 50 }).collect();
            let mut a = Analysis::from_reading(first.clone());
            a.seq = Sequence {
                messages: vec![SeqMessage { span, reading: Some(first), unknown: Vec::new(), unsupported: false }],
                choices: vec![Choice { message: 0, alternatives, question, ask: true }],
            };
            Some((a, true))
        }
        Guess::Unknown => None,
    }
}

/// The plural a word of the world's files is written with ("grandchild", "grandchildren").
pub(super) fn plural_of(lemma: &str) -> Option<&'static str> {
    let words = &worldgraph::graph().words;
    words.find(lemma).iter().map(|h| words.lexeme(h.lexeme))
        .find(|l| l.pos == Pos::Noun && !l.mass && !l.plural_only && l.lemma == lemma)?
        .form(worldgraph::lexicon::Form::Plural)
}

/// Whether the speaker has the word of an entry: everyone has it with no [`Wording`] set, otherwise the draw is
/// `fnv(seed|name) % 100`, a function of the seed and the entry only.
fn has_word(g: &Graph, n: NodeId) -> bool {
    let Some(w) = WORDING.with(|c| c.get()) else { return true };
    let roll = worldgraph::fnv(&format!("{}|{}", w.seed, g.node(n).id)) % 100;
    g.knows_word(n, w.interest, w.old, roll)
}

/// Whether an entry is a deed with no noun for it: what it is in words is then "to ...", and a purpose says it so.
pub(super) fn is_deed(key: u32) -> bool {
    let g = worldgraph::graph();
    g.by_key(key).is_some_and(|n| g.words.noun(n).is_none() && g.words.verb(n).is_some())
}

/// The noun group that says an `Ent::Entry`: "a baker", "flour" with the word of the entry, what it is in words ("a small bird that
/// hunts at night") for a speaker who lacks the word or an entry that has none.
pub(super) fn entry_group(key: u32) -> Result<NounGroup, Gap> {
    let g = worldgraph::graph();
    let n = g.by_key(key).ok_or(Gap::Unsupported("an entry the graph does not know"))?;
    let group = |det: Det, head: NounHead, number: Number| NounGroup { det, adjectives: Vec::new(), head, number, quantity: None, of: None, relative: None, and: None };
    match g.words.noun(n) {
        Some(l) if has_word(g, n) => Ok(if l.plural_only {
            group(Det::None, NounHead::Name(l.lemma.clone()), Number::Plural)
        } else {
            group(if l.mass { Det::None } else { Det::A }, NounHead::Noun(l.lemma.as_str()), Number::Singular)
        }),
        // describe() has its own article: it is a name to the noun group, which adds nothing
        _ => Ok(group(Det::None, NounHead::Name(g.describe(n, 1, &[])), Number::Singular)),
    }
}

#[cfg(test)]
#[path = "worldread_tests.rs"]
mod tests;
