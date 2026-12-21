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

/// Whether the speaker has the word of an entry: everyone has it with no [`Wording`] set, otherwise the draw is
/// `fnv(seed|name) % 100`, a function of the seed and the entry only.
fn has_word(g: &Graph, n: NodeId) -> bool {
    let Some(w) = WORDING.with(|c| c.get()) else { return true };
    let roll = worldgraph::fnv(&format!("{}|{}", w.seed, g.node(n).id)) % 100;
    g.knows_word(n, w.interest, w.old, roll)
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
mod tests {
    use super::*;
    use crate::english::constructions::{nobody, say, Who};
    use crate::english::compose::Style;
    use crate::english::entry::entries_for;
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    use crate::mcl::{Message, Node};

    /// Up to `n` entries with a plain noun that the dictionary lacks and the legend does not name, in the order of the graph.
    fn strangers(n: usize) -> Vec<(u32, String)> {
        let g = worldgraph::graph();
        let mut out = Vec::new();
        for i in 0..g.nodes.len() {
            let node = i as NodeId;
            if g.names_of("legend", node).next().is_some() {
                continue;
            }
            let Some(l) = g.words.noun(node) else { continue };
            let plain = l.lemma.chars().all(|c| c.is_ascii_lowercase()) && !l.mass && !l.plural_only && !l.local;
            if plain && entries_for(&l.lemma).next().is_none() {
                out.push((g.key_of(node), l.lemma.clone()));
                if out.len() == n {
                    break;
                }
            }
        }
        out
    }

    fn who() -> Who<'static> {
        Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &no_sex, name: &nobody }
    }

    fn no_sex(_: &Ent) -> Option<bool> {
        None
    }

    fn see(key: u32) -> Message {
        let g = worldgraph::graph();
        let id = g.node(g.by_key(key).unwrap()).id.clone();
        Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:now | n1 En speaker | n2 En entry:{id}")).unwrap()
    }

    #[test]
    fn the_switch_is_off_by_default_and_per_thread() {
        assert!(!worldgraph_enabled());
        set_worldgraph(true);
        assert!(worldgraph_enabled());
        std::thread::spawn(|| assert!(!worldgraph_enabled())).join().unwrap();
        set_worldgraph(false);
        assert_eq!(read_noun(&["stag".to_string()]), None);
        assert_eq!(phrase("someone who shapes clay"), Phrase::Unknown);
    }

    #[test]
    fn an_entry_is_one_form_in_bytes_text_and_validity() {
        let (key, _) = strangers(1).remove(0);
        let m = see(key);
        assert!(m.validate().is_ok());
        let b = m.to_bytes();
        assert_eq!(b[..2], crate::mcl::VERSION_ENTRY.to_le_bytes());
        assert_eq!(Message::from_bytes(&b).unwrap(), m);
        assert_eq!(Message::parse(&m.spell()).unwrap(), m);
        // refused in versions 2 and 3, which have no such form
        for v in [crate::mcl::VERSION, crate::mcl::VERSION_KIND] {
            let mut old = b.clone();
            old[..2].copy_from_slice(&v.to_le_bytes());
            assert!(Message::from_bytes(&old).is_err());
        }
        // a number the graph does not know, and an entry that has a name in the legend, are not valid
        let mut bad = m.clone();
        bad.nodes[2] = Node::En(Ent::Entry(1));
        assert!(bad.validate().is_err());
        let g = worldgraph::graph();
        let named = g.named("thing", "Loaf").and_then(|n| match n {
            worldgraph::Named::Concept(n) => Some(n),
            _ => None,
        });
        if let Some(n) = named {
            bad.nodes[2] = Node::En(Ent::Entry(g.key_of(n)));
            assert!(bad.validate().is_err());
        }
    }

    #[test]
    fn an_entry_is_said_with_its_word_and_read_back_as_the_same_message() {
        let cx = LanguageContext::everything();
        set_worldgraph(true);
        let (mut said_count, mut read_back) = (0, 0);
        for (key, lemma) in strangers(40) {
            let m = see(key);
            let Ok(said) = say(&m, &who(), Style { contract: true }) else { continue };
            assert!(said.contains(&lemma), "{said}");
            said_count += 1;
            let back = Engine.analyze(&said, &cx).readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| (**m).clone());
            if back.as_ref().is_some_and(|b| b.nodes.iter().any(|n| matches!(n, Node::En(Ent::Entry(k)) if *k == key))) {
                // the tense of a plain statement (" t:now") is said by one side only; the rest is the same message
                assert_eq!(back.unwrap().spell().replace(" t:now", ""), m.spell().replace(" t:now", ""), "{said}");
                read_back += 1;
            }
        }
        set_worldgraph(false);
        assert!(said_count > 0, "no entry of the graph was said");
        assert!(read_back > 0, "no line with an entry of the graph was read back");
    }

    #[test]
    fn a_speaker_without_the_word_says_what_it_is_and_the_draw_is_pure() {
        let g = worldgraph::graph();
        let (key, lemma) = strangers(1).remove(0);
        let n = g.by_key(key).unwrap();
        // the word is the same wherever nobody is set
        assert_eq!(entry_group(key).unwrap().head, NounHead::Noun(g.words.noun(n).unwrap().lemma.as_str()));
        // a seed the entry's draw does not favour: the speaker has no word for it, and always the same one
        let lacking = (0..500u32).map(|seed| Wording { interest: 0, old: false, seed }).find(|w| {
            set_wording(Some(*w));
            !has_word(g, n)
        });
        if let Some(w) = lacking {
            set_wording(Some(w));
            let a = entry_group(key).unwrap();
            assert_eq!(a, entry_group(key).unwrap());
            assert!(matches!(a.head, NounHead::Name(ref s) if !s.is_empty()), "{lemma}");
        }
        set_wording(None);
    }

    #[test]
    fn a_line_left_unread_is_read_by_the_graph_only_with_the_switch_on() {
        let (key, lemma) = strangers(1).remove(0);
        let line = format!("A {lemma}.");
        assert!(whole_line(&line).is_none());
        set_worldgraph(true);
        let (a, asked) = whole_line(&line).expect("the noun of the graph names the line");
        assert!(!asked);
        let m = a.readings[0].utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).unwrap();
        assert!(m.validate().is_ok() && m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Entry(k)) if *k == key)));
        // a question asked back is a tie that the repair asks about
        if let Some((a, true)) = whole_line("someone who shapes") {
            let q = match crate::english::repair(&a, &[]) {
                Some(crate::english::Repair::Ambiguous(q)) => q,
                other => panic!("{other:?}"),
            };
            assert!(q.starts_with("Do you mean "), "{q}");
        }
        set_worldgraph(false);
        assert!(whole_line(&line).is_none());
    }

    #[test]
    fn a_line_of_known_words_is_not_asked_a_guess() {
        set_worldgraph(true);
        // every word known, or a name or "I'm" as written: no question of a guess (decision 307)
        for line in ["I trade in salt.", "I came to find work.", "I plan to stay.", "I came to see the market.", "I come from far away.", "I love this town.", "Mira sent me.", "I'm the one who called.", "I bake bread.", "I catch fish.", "I know how to bake."] {
            assert_eq!(phrase(line), Phrase::Unknown, "{line}");
        }
        // a word the graph does not know is still read: taken or asked, never silent
        let zorbel = phrase("I trade in zorbel.");
        assert!(matches!(zorbel, Phrase::Take(_) | Phrase::Ask(_)), "{zorbel:?}");
        set_worldgraph(false);
    }

    #[test]
    fn a_phrase_is_taken_asked_or_not_understood() {
        set_worldgraph(true);
        assert_eq!(phrase("zzqx vvkk"), Phrase::Unknown);
        assert_eq!(take_question(), None);
        // whatever the graph makes of a description, it is one of the three and the question is English
        match phrase("someone who shapes clay") {
            Phrase::Take(e) => assert!(matches!(e, Ent::Entry(_) | Ent::Desc { .. })),
            Phrase::Ask(q) => assert!(q.starts_with("Do you mean ") && q.ends_with('?'), "{q}"),
            Phrase::Unknown => {}
        }
        set_worldgraph(false);
    }

    /// The first reading of a line as the spelling of its message, and what the reader left unknown or class-only.
    fn reads(line: &str) -> (String, usize, usize) {
        let cx = LanguageContext::everything();
        let a = Engine.analyze(line, &cx);
        let m = a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell()).unwrap_or_else(|| format!("{:?}", a.readings.first().map(|r| r.utt.act)));
        (m, a.unknown.len(), a.class_only.len())
    }

    #[test]
    fn a_word_of_an_entry_is_read_as_the_entry_and_not_by_its_class() {
        set_worldgraph(true);
        // "hunter" and "healer" stand in the table of words known by class, "soldier", "god" and "story" in no table
        for (line, word, theme) in [
            ("I am a hunter.", "entry:hunter", false),
            ("I am a soldier.", "entry:soldier", false),
            ("What is a hunter?", "entry:hunter", true),
            ("What is a peddler?", "entry:peddler", true),
            ("What is a god?", "entry:god", true),
            ("What is a story?", "entry:story", true),
        ] {
            let (m, unknown, class_only) = reads(line);
            assert!(m.contains(word), "{line}: {m}");
            assert_eq!((unknown, class_only), (0, 0), "{line}");
            // the kind of a question is the theme, what is asked is its quality
            assert_eq!(m.contains(&format!("theme:n1 quality:n2 | n1 En {word}")), theme, "{line}: {m}");
        }
        set_worldgraph(false);
    }

    #[test]
    fn a_sentence_is_not_the_description_of_a_thing() {
        set_worldgraph(true);
        for line in ["I hate you.", "Do you believe in gods?", "Is there anything to eat?", "Have you ever been in love?", "Do you dream?"] {
            assert!(whole_line(line).is_none(), "{line}");
        }
        // a noun group is still the thing it names, and with a question mark it is a question about it
        let (a, _) = whole_line("A helmet.").expect("a noun group");
        assert_eq!(a.readings[0].utt.act, Act::Assert);
        let (a, _) = whole_line("A helmet?").expect("a noun group asked");
        assert_eq!(a.readings[0].utt.act, Act::AskIf);
        set_worldgraph(false);
    }

    #[test]
    fn casual_spellings_read_as_their_words() {
        let cx = LanguageContext::everything();
        let same = |casual: &str, plain: &str| {
            let (a, b) = (Engine.analyze(casual, &cx), Engine.analyze(plain, &cx));
            let key = |a: &Analysis| a.readings.first().map(|r| (r.utt.act, r.utt.content.as_ref().map(|c| (c.pred, c.agent.clone(), c.patient.clone(), c.thing.clone()))));
            assert_eq!(key(&a), key(&b), "{casual}");
            assert!(key(&a).is_some(), "{casual} is not read");
        };
        same("u got bread?", "You got bread?");
        same("gimme bread", "give me bread");
        same("wat is bread", "what is bread");
    }

    #[test]
    fn the_words_players_say_are_words_of_the_lexicon() {
        for w in "business care charge friendly starving favorite favourite color colour mind first repeat meaning love hate die quest mission errand bounty payment robot internet plus harbor fighter mage".split_whitespace() {
            assert!(!crate::english::morph::analyse(w).is_empty() || crate::english::general::after(crate::english::lexicon::lookup(w), w).noun.is_some(), "{w} is in no dictionary");
        }
        // a spelling of an entry of the world's files
        set_worldgraph(true);
        for w in ["traveler", "warrior", "adventurer", "armor", "death"] {
            assert!(entry_noun(w), "{w}");
        }
        set_worldgraph(false);
    }

    /// The act, event and message of the first reading of a line.
    fn shape(line: &str) -> Option<(Act, Option<Concept>, String)> {
        let cx = LanguageContext::everything();
        let a = Engine.analyze(line, &cx);
        let r = a.readings.first()?;
        let m = r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell()).unwrap_or_default();
        Some((r.utt.act, r.utt.content.as_ref().map(|c| c.pred), m))
    }

    #[test]
    fn a_function_word_is_never_shadowed_by_a_noun_of_the_world() {
        let g = worldgraph::graph();
        set_worldgraph(true);
        let mut both: Vec<String> = g.words.lexemes.iter().filter(|l| l.pos == Pos::Noun && !l.lemma.contains(' ') && is_function_word(&l.lemma)).map(|l| l.lemma.clone()).collect();
        both.sort();
        both.dedup();
        assert!(both.iter().any(|w| w == "will"), "{both:?}");
        for w in &both {
            assert!(entry_nouns(w).is_empty(), "{w}");
        }
        let mut lines: Vec<String> = vec!["Will you help?".into(), "I will pay.".into()];
        lines.extend(both.iter().filter(|w| *w != "will").take(3).map(|w| format!("I know the {w}.")));
        let with: Vec<_> = lines.iter().map(|l| shape(l).map(|s| (s.0, s.1))).collect();
        set_worldgraph(false);
        for (l, w) in lines.iter().zip(with) {
            assert_eq!(shape(l).map(|s| (s.0, s.1)), w, "{l}");
        }
    }

    #[test]
    fn questions_of_what_is_keep_their_reading() {
        set_worldgraph(true);
        for l in ["What is the price?", "What is a fair price?", "What is your name?", "What is the news?", "What is a good tool for this?"] {
            let Some((_, _, m)) = shape(l) else { continue };
            assert!(!m.contains("quality:n2 | n1 En D") || !m.ends_with("n2 En asked"), "{l}: {m}");
        }
        set_worldgraph(false);
    }

    #[test]
    fn a_request_for_an_entry_noun_is_read_as_for_a_known_noun() {
        set_worldgraph(true);
        for (line, known) in [("Give me a helmet.", "Give me an axe."), ("I want a helmet.", "I want an axe."), ("Do you have a helmet?", "Do you have an axe?"), ("I am looking for a peddler.", "I am looking for a baker.")] {
            let (a, b) = (shape(line).unwrap_or_else(|| panic!("{line} is unread")), shape(known).expect("known"));
            assert_eq!((a.0, a.1), (b.0, b.1), "{line}");
        }
        set_worldgraph(false);
    }
}
