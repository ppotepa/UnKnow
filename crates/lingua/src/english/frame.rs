//! The clause read by its words (packet 5L10, docs/lingua.md section 8.1): the part of the reader that
//! takes the tense, aspect and modality of a clause from its verb group, the concept from its verb,
//! the roles from the verb's valency, and the act from the way the line is worded.
//!
//! The older parser reads a clause for the roles the town's answers ask for and keeps no tense,
//! aspect or modality; it reads a verb it does not know as `Do` and some wordings of the composer as
//! another act or not at all ("Bread can't be good.", "Yes. Bread is good."). This reader makes the
//! verb group of the clause simple, cuts the rest of the clause into noun groups and prepositional
//! complements, gives them their roles by [`super::roles::fill`], and builds the message of the
//! event the verb names. A reading stands only when the composer, saying the message read, says
//! the line again with the line's own words (the act is the first that does): nothing is made up.
//! An older reading of the town's concepts keeps its act and content and takes the message beside
//! them in [`Frame`]; [`super::adapt::reading_to_mcl`] gives that message.

use super::adapt::reading_to_mcl;
use super::chunk::Form;
use super::constructions::{say, say_set, Setting, Who};
use super::compose::Style;
use super::plan::{ClauseType, Modal, Tense as PTense, VerbGroup};
use super::segment::segment;
use super::token::tokenize;
use super::verbgroup::verb_words;
use super::{Analysis, Content, Frame, LanguageContext, Reading};
use crate::mcl::{self, Aspect, Ent, IfKind, Modality, Tense};

mod b2;
pub(super) use b2::over;

/// The simple clauses a line may be: its words with the verb group made present and plain, each
/// with the group it had and whether it was a question.
#[derive(Clone)]
pub(super) struct Clause {
    /// The clause as a line: a statement with the verb group made present and plain; a question as the composer words it, the
    /// subject between the operator and the rest of the verb group ("Do you not want ...", for "Don't you want ...").
    pub(super) line: String,
    pub(super) group: VerbGroup,
    pub(super) question: bool,
    /// "Avoid you.": no subject, the one spoken to.
    pub(super) command: bool,
    pub(super) before: Vec<String>,
    pub(super) after: Vec<String>,
}

/// Whether the reading is said with the line's words by the composer.
fn says(r: &Reading, text: &str) -> bool {
    worded_as(&reading_to_mcl(r).0, text)
}

// ----------------------------------------------------------------------- the clause by its words

use super::entry::entries_for;
use super::lexicon::number_word;
use super::morph::{analyse, verb_form, Cat, Features, NForm, VForm};
use super::roles::{fill, Comps, Filled, Role as RRole, Roles};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Attrs, Message, Node, NodeId, Op, Role};

mod conjoined;
pub(super) use self::conjoined::{conjoin, joined_by};
use self::conjoined::OPENERS;
use self::conjoined::parity;
pub(super) use self::conjoined::with_asked;
pub(crate) use self::conjoined::worded;
pub(super) use self::conjoined::worded_as;
use self::conjoined::ACTS;
use self::conjoined::frame_of;
pub(super) use self::conjoined::frames_of;
use self::conjoined::joined_frames;
use self::conjoined::simple_clauses;
mod heads;
use self::heads::node_of_h;
use self::heads::comps_of;
use self::heads::peel_tail;
mod plain;
use self::plain::clause_message_plain;
mod direct;
pub(super) use self::direct::takes_up;
use self::direct::found;
use self::direct::direct;
pub(super) use self::direct::fronted_roles;
pub(super) use self::direct::shifted;
mod improve;
pub use self::improve::improve;

const PREPS: [&str; 12] = word_list!(FRAME_PREPS);
const DETS: [&str; 7] = word_list!(FRAME_DETS);
/// The possessive determiners the reader takes as the holder of a thing ("my axe": `Desc.of`, 6L7). "her" is
/// a pronoun first and is not read as one.
const POSS: [&str; 6] = word_list!(FRAME_POSS);
/// Words that name a day: they end a noun group before them ("the bread today").
const DAY_WORDS: [&str; 4] = word_list!(FRAME_DAY_WORDS);
const PRONOUNS: [&str; 18] = word_list!(FRAME_PRONOUNS);

fn lower(w: &str) -> String {
    w.to_lowercase()
}

/// The event concept of a verb lemma: the verb's own, else the event of the view its sense names (`languages/en/semantics/families.ron`,
/// "purchase" is the verb of the view "Buy"), so that a verb the table gives no concept is read through the data of its family.
fn event_of(lemma: &str) -> Option<crate::mcl::Concept> {
    let own = entries_for(lemma)
        .filter(|e| e.cat == Cat::Verb)
        .filter_map(|e| e.concept)
        .find(|c| legend::get(*c).is_some_and(|e| e.class == Class::Event));
    own.or_else(|| {
        let table = super::attach::table();
        let sense = entries_for(lemma).any(|e| e.cat == Cat::Verb).then(|| table.view_of(lemma)).flatten()?;
        Some(table.concept(sense)).filter(|c| legend::get(*c).is_some_and(|e| e.class == Class::Event))
    })
}

/// The concept of a noun spelt as the words say it, and whether it is plural.
fn noun_concept(words: &[String]) -> Option<(crate::mcl::Concept, bool)> {
    let last = lower(words.last()?);
    for a in analyse(&last) {
        if a.cat != Cat::Noun {
            continue;
        }
        let plural = matches!(a.features, Features::Noun(NForm::Plural));
        let lemma = if words.len() > 1 {
            let mut v: Vec<String> = words[..words.len() - 1].iter().map(|w| lower(w)).collect();
            v.push(a.lemma.to_string());
            v.join(" ")
        } else {
            a.lemma.to_string()
        };
        let found = entries_for(&lemma).filter(|e| e.cat == Cat::Noun).find_map(|e| e.concept);
        if let Some(c) = found {
            return Some((c, plural));
        }
    }
    None
}

fn adjective_concept(w: &str) -> Option<crate::mcl::Concept> {
    let w = lower(w);
    // "better" has a concept of its own, which says more than a form of "good" does
    if let Some(c) = entries_for(&w).filter(|e| e.cat == Cat::Adj).find_map(|e| e.concept) {
        return Some(c);
    }
    for a in analyse(&w) {
        if a.cat == Cat::Adj {
            if let Some(c) = entries_for(a.lemma).filter(|e| e.cat == Cat::Adj).find_map(|e| e.concept) {
                return Some(c);
            }
        }
    }
    None
}

/// What a pronoun of the third person stands for in the listener's context (packet 6L6): the person, thing or
/// place last spoken of. The context does not know a person's sex, so "he" takes the newest person of an odd
/// number and "she" the newest of an even one (the composer's own parity, `parity`), the newest person of
/// either where there is none of that kind; with nobody spoken of the pronoun stays unknown.
fn bound(w: &str, cx: &LanguageContext) -> Ent {
    let place = |r: &super::Referent| {
        super::adapt::to_legend(r.concept).is_some_and(|c| legend::get(c).is_some_and(|e| e.class == Class::Place))
    };
    let newest = |keep: &dyn Fn(&super::Referent) -> bool| cx.referents.iter().rev().find(|r| keep(r));
    match w {
        "he" | "him" => newest(&|r| r.person && r.id % 2 == 1).or_else(|| newest(&|r| r.person)).map_or(Ent::Unknown, |r| Ent::Person(r.id)),
        "she" | "her" => newest(&|r| r.person && r.id % 2 == 0).or_else(|| newest(&|r| r.person)).map_or(Ent::Unknown, |r| Ent::Person(r.id)),
        // "it" is the newest thing or place spoken of that is no person (decision 376)
        "it" => newest(&|r| !r.person).map_or(Ent::Unknown, |r| if place(r) { Ent::Place(r.id) } else { Ent::Thing(r.id) }),
        // "here" is the place where the line is said, when the context says it (docs/lingua.md 19.6)
        "here" if cx.here.is_some() => cx.here.map_or(Ent::Unknown, Ent::Place),
        // "there" is the place last spoken of in the talk: a named place over a kind of place
        "there" if mention_place(cx).is_some() => mention_place(cx).map_or(Ent::Unknown, Ent::Place),
        _ => newest(&|r| !r.person && place(r)).map_or(Ent::Unknown, |r| Ent::Place(r.id)),
    }
}

/// The world id of the place last mentioned in the talk (`cx.mentions`, newest first).
fn mention_place(cx: &LanguageContext) -> Option<u32> {
    let places = || cx.mentions.iter().filter(|m| m.kind == super::reference::Kind::Place && m.id.is_some());
    places().find(|m| m.concept != crate::concepts::Concept::Place).or_else(|| places().next()).and_then(|m| m.id)
}

/// Whether the words are a place's name of two or more capitalised words whose last is a kind of place ("Market Square").
pub(super) fn place_name(words: &[String]) -> bool {
    let capital = |w: &String| w.chars().next().is_some_and(char::is_uppercase) && w.chars().all(|c| c.is_alphabetic() || c == '\'');
    words.len() >= 2
        && words.iter().all(capital)
        && !words.iter().any(|w| PRONOUNS.contains(&lower(w).as_str()) || DETS.contains(&lower(w).as_str()))
        && is_place(&words[words.len() - 1])
}

/// Whether the word is a kind of place ("square", "house").
pub(super) fn is_place(word: &String) -> bool {
    noun_concept(std::slice::from_ref(word)).is_some_and(|(c, _)| legend::get(c).is_some_and(|e| e.class == Class::Place))
}

/// Whether word `i` is in a run of capitalised words, not at the start of the line, that names a place ("Market Square").
fn in_place_name(words: &[String], i: usize) -> bool {
    let cap = |w: &String| w.chars().next().is_some_and(char::is_uppercase);
    if i == 0 || !cap(&words[i]) {
        return false;
    }
    let mut a = i;
    while a > 1 && cap(&words[a - 1]) {
        a -= 1;
    }
    let mut b = i + 1;
    while b < words.len() && cap(&words[b]) {
        b += 1;
    }
    b - a >= 2 && place_name(&words[a..b])
}

/// Whether the word is a person's name: capitalised in the line, and no word the lexicon or the grammar knows ("Hi Win!",
/// "Actually, forget it.").
pub(super) fn is_name(w: &str) -> bool {
    if !w.chars().next().is_some_and(char::is_uppercase) || !w.chars().all(|c| c.is_alphabetic() || c == '\'') {
        return false;
    }
    let low = lower(w);
    !PRONOUNS.contains(&low.as_str())
        && !DETS.contains(&low.as_str())
        && entries_for(&low).next().is_none()
        && !super::lexicon::is_function(&low)
        // a word of talk or of the grammar that opens a line is nobody: "Hi", "Please", "Actually"
        && !super::peel::talk_word(&low)
        && !class_word(&low)
}

/// Whether the word has a row in the table of word classes. The table never changes, so its words are sorted once.
fn class_word(low: &str) -> bool {
    static WORDS: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    let words = WORDS.get_or_init(|| {
        let mut words: Vec<&'static str> = crate::english::graph::classes::rows().iter().map(|r| r.word).collect();
        words.sort_unstable();
        words
    });
    words.binary_search(&low).is_ok()
}

/// As [`node_of`], a name of the words being put in `names` and standing as `Ent::Name`. A possessive noun
/// group ("my axe") is not read here (it needs a holder node: [`node_of_h`]).
fn node_of_n(words: &[String], cx: &LanguageContext, names: &mut Vec<String>) -> Option<Node> {
    let mut holder = None;
    node_of_h(words, cx, names, &mut holder).filter(|_| holder.is_none())
}

/// Whether the word can name a quality, also when it names a thing too ("cold").
pub(super) fn names_quality(word: &str) -> bool {
    adjective_concept(word).is_some()
}

/// What a phrase names when it stands alone: a quality (`true`), or a thing or someone named; none for a pronoun or no phrase.
pub(super) fn names_alone(words: &[String], cx: &LanguageContext) -> Option<bool> {
    if PRONOUNS.contains(&lower(words.first()?).as_str()) {
        return None;
    }
    if let ([one], Some(_)) = (words, adjective_concept(words.last()?)) {
        if noun_concept(std::slice::from_ref(one)).is_none() {
            return Some(true);
        }
    }
    let mut holder = None;
    match node_of_h(words, cx, &mut Vec::new(), &mut holder)? {
        Node::En(Ent::Desc { .. } | Ent::Name(_) | Ent::Entry(_) | Ent::Kind(_)) => Some(false),
        _ => None,
    }
}

/// The message of a clause read by its words alone, with the act left open.
fn clause_message(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    clause_message_open(c, f, cx).filter(|m| m.validate().is_ok())
}

/// As [`clause_message`], not yet checked for the roles its event needs (a question about one of
/// them leaves it out: "where the inn is").
pub(super) fn clause_message_open(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    if let Some(m) = clause_message_plain(c, f, cx) {
        return Some(m);
    }
    // A price tail the verb's patterns do not name ("I will kill the boar for 15 coins."): the coins of the same event,
    // as "I'll pay you four coins." has them.
    let (bare, price) = price_tail(c)?;
    let mut m = clause_message_plain(&bare, f, cx)?;
    let mut names = Vec::new();
    let coins = node_of_n(&price, cx, &mut names)?;
    if !matches!(coins, Node::Nu { coins: true, .. }) {
        return None;
    }
    let id = NodeId(m.nodes.len() as u8);
    match m.nodes.first_mut() {
        Some(Node::Ev { roles, .. }) if !roles.iter().any(|(r, _)| *r == Role::Amount) => roles.push((Role::Amount, id)),
        _ => return None,
    }
    m.nodes.push(coins);
    Some(m)
}

/// The clause without a trailing "for N coins", and those three words: the price a clause names after its event.
fn price_tail(c: &Clause) -> Option<(Clause, Vec<String>)> {
    let n = c.after.len();
    if n < 3 || lower(&c.after[n - 3]) != "for" || !matches!(lower(&c.after[n - 1]).as_str(), "coin" | "coins") {
        return None;
    }
    let amount = lower(&c.after[n - 2]);
    if amount.parse::<u32>().is_err() && number_word(&amount).is_none() {
        return None;
    }
    let mut bare = c.clone();
    bare.after.truncate(n - 3);
    Some((bare, c.after[n - 2..].to_vec()))
}

/// Whether the listener has every concept of the message (of the 115 a villager says it must be in the
/// vocabulary; the rest the reader understands always).
pub(super) fn message_known(m: &Message, cx: &LanguageContext) -> bool {
    let known = |c: crate::mcl::Concept| match super::adapt::from_legend(c) {
        Some(e) => !super::Concept::ALL.contains(&e) || cx.knows.binary_search(&e).is_ok(),
        None => true,
    };
    m.nodes.iter().all(|n| match n {
        Node::Ev { concept, .. } => known(*concept),
        Node::En(Ent::Desc { concept, .. }) => known(*concept),
        _ => true,
    })
}

/// The act of the town's older frame nearest to an act of MCL.
pub(super) fn old_act(a: mcl::Act) -> super::Act {
    use mcl::Act as A;
    match a {
        A::AskIf => super::Act::AskIf,
        A::AskWh => super::Act::AskWh(super::Wh::What),
        A::Request => super::Act::Request,
        A::Offer => super::Act::Offer,
        A::Promise => super::Act::Promise,
        A::Propose => super::Act::Propose,
        A::Refuse => super::Act::Refuse,
        A::Warn => super::Act::Warn,
        A::Exclaim => super::Act::Exclaim,
        A::Clarify => super::Act::Clarify,
        _ => super::Act::Assert,
    }
}

/// Whether an act could be worded as the line is, by what the composer adds to a clause under it: a modal
/// (request, order, permission, offer, advice, proposal), the future (promise, threat, refusal), a
/// negation (denial, refusal, prohibition) and an opening ("Yes.", "No.", "Be careful.", "Oh!").
fn act_fits(act: mcl::Act, g: &VerbGroup, command: bool, text: &str) -> bool {
    use mcl::Act as A;
    let opens = |o: &str| text.starts_with(o);
    match act {
        A::Order | A::Invite | A::Forbid if command => true,
        _ if command => matches!(act, A::Assert),
        A::Request | A::Offer | A::Permit | A::Order | A::Invite | A::Advise | A::Forbid if g.modal.is_none() => false,
        A::Promise | A::Threaten if g.tense != PTense::Future => false,
        A::Refuse if g.tense != PTense::Future || !g.negative => false,
        A::Deny if !g.negative => false,
        A::Confirm => opens("Yes. "),
        A::Correct => opens("No. "),
        A::Warn => opens("Be careful. "),
        A::Exclaim => opens("Oh! "),
        _ => true,
    }
}

/// The line without its "any" ("Do you have any bread?" to "Do you have bread?"), when it has one.
fn without_any(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split(' ').collect();
    let i = words.iter().position(|w| w.eq_ignore_ascii_case("any"))?;
    let mut out: Vec<String> = words.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, w)| w.to_string()).collect();
    if i == 0 {
        let mut cs = out[0].chars();
        let first: String = cs.next()?.to_uppercase().chain(cs).collect();
        out[0] = first;
    }
    Some(out.join(" "))
}

/// MCL has no "no" before a thing: "I have no bread." is the message of "I don't have bread." (6L9). The line
/// with "have no" or "has no" said with the negation on the verb, or none when it has neither.
fn without_no(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split(' ').collect();
    let i = words.iter().position(|w| w.eq_ignore_ascii_case("no"))?;
    let verb = words.get(i.checked_sub(1)?)?.to_lowercase();
    let neg = match verb.as_str() {
        "have" => "don't have",
        "has" => "doesn't have",
        _ => return None,
    };
    let mut out: Vec<String> = words[..i - 1].iter().map(|w| w.to_string()).collect();
    out.push(neg.to_string());
    out.extend(words[i + 1..].iter().map(|w| w.to_string()));
    Some(out.join(" "))
}

// ----------------------------------------------------------------------- joined clauses


/// Whether the older reading names another event than the line's verb does (a verb it does not know is read as `Do`, `attack` as `Do`).
/// `steal` is read as `Steal`; a `Take` is not accepted for it: `Take` is only the general view of a theft, not the same event.
fn collapsed(r: &Reading, text: &str) -> bool {
    let Some(c) = r.utt.content.as_ref() else { return true };
    let old = super::adapt::to_legend(c.pred);
    let same = |x: crate::mcl::Concept| Some(x) == old;
    simple_clauses(text).iter().any(|k| event_of(k.group.lemma).is_some_and(|x| !same(x)) || (k.group.lemma != "be" && old.is_some_and(|o| legend::name_of(o) == "Be")))
}

// The analysis of a line, with the whole message of the line's words where the composer does not
// say the older parser's reading with them and does say this one. An older reading of the town's
// concepts keeps its act and its content (the town's answers rest on them) and takes the message
// beside them, which is what [`reading_to_mcl`] gives; an older reading that is none, or that names
// another event than the line's verb, is replaced.
thread_local! {
    static ENABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// The switch of packet 5L10: with it off (this thread) the reader is the older parser alone, as before the packet.
pub fn set_enabled(on: bool) {
    ENABLED.with(|e| e.set(on));
}

/// Whether the new reader is on (it is, by default).
pub fn enabled() -> bool {
    ENABLED.with(|e| e.get())
}

/// Whether the line has a word the older reading binds otherwise than this reader does: a pronoun the listener
/// has a referent for (the older parser takes the newest), and "flour", which the older lexicon has as the wheat and
/// the legend as the flour.
fn has_own_binding(text: &str, cx: &LanguageContext) -> bool {
    tokenize(text).iter().any(|t| match t.t.as_str() {
        "he" | "him" | "she" | "her" | "it" | "there" | "here" => !cx.referents.is_empty(),
        "flour" => true,
        _ => false,
    })
}

/// The words of a line as MCL keeps them: lower case, contractions open, and what the message does not carry left out
/// (articles, "please", "just", "a loaf of", "possibly"), "could" as "can", "going to" as "will", "this" as "the",
/// the part of the night or the day as the day.
fn loose(text: &str) -> String {
    let mut t = format!(" {} ", text.to_lowercase().replace(['?', '.', ',', '!'], " "));
    for (from, to) in [
        ("'ll ", " will "), ("'m ", " am "), ("n't ", " not "), ("'d ", " would "), ("'s ", " is "), ("'re ", " are "), ("won't", "will not"),
        (" am going to ", " will "), (" is going to ", " will "), (" are going to ", " will "), (" could ", " can "), (" would ", " will "),
        (" a loaf of ", " "), (" a few ", " "), (" a piece of ", " "), (" please ", " "), (" just ", " "), (" possibly ", " "), (" this ", " the "),
        (" that ", " the "), (" tonight ", " today "), (" last night ", " yesterday "), (" this morning ", " today "), (" anyone ", " someone "),
        (" any ", " "), (" there ", " "), (" nearby ", " near "),
    ] {
        while t.contains(from) {
            t = t.replace(from, to);
        }
    }
    t.split_whitespace().filter(|w| !matches!(*w, "a" | "an" | "the" | "and" | "oh")).collect::<Vec<_>>().join(" ")
}

/// Whether the composer says the message as the line, up to [`loose`].
fn loosely_said(m: &Message, text: &str) -> bool {
    let want = loose(text);
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::constructions::nobody };
    [true, false].iter().any(|c| say(m, &who, Style { contract: *c }).ok().is_some_and(|s| loose(&s) == want))
}

/// The older reading's message as the frame message, when it lost nothing and the composer says it as the line.
fn adopt_old_message(text: &str, a: &mut Analysis) {
    let Some(mut first) = a.readings.first().cloned() else { return };
    if first.utt.content.is_none() || !a.unknown.is_empty() || a.unsupported.is_some() {
        return;
    }
    let (message, lost) = reading_to_mcl(&first);
    if !lost.0.is_empty() || message.validate().is_err() {
        return;
    }
    let said = worded_as(&message, text) || without_any(text).is_some_and(|t| worded_as(&message, &t)) || without_no(text).is_some_and(|t| worded_as(&message, &t)) || loosely_said(&message, text);
    if !said {
        return;
    }
    #[cfg(test)]
    super::analyze::shape::seen("frame/adopt_old_message", true);
    if let Some(c) = first.utt.content.as_mut() {
        c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(message)) });
    }
    a.readings[0] = first.clone();
    if let Some(s) = a.sentences.first_mut() {
        *s = first;
    }
}



/// The message of the question of the addressee's name as the rows `mem-who` and `mem-name-yours` of the package read it
/// ("who" for the first): without it the plan is heard as "what do you have".
pub(super) fn name_frame(who: bool) -> Option<super::Frame> {
    let said = if who {
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En asked | n2 En addressee"
    } else {
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n3 t:now a:state | n1 En D Name of:n2 given | n2 En addressee | n3 En asked"
    };
    let message = Some(crate::mcl::Message::parse(said).ok()?.into());
    Some(super::Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message })
}

#[cfg(test)]
mod switch_tests;

#[cfg(test)]
mod steal_tests;

#[cfg(test)]
mod probe_clauses {
    use super::*;
    #[test]
    #[ignore]
    fn clauses() {
        let cx = LanguageContext::everything();
        for l in std::env::var("PROBE").unwrap_or_default().split('|') {
            let toks = tokenize(l);
            let w: Vec<String> = toks.iter().map(|t| t.t.clone()).collect();
            let refs: Vec<&str> = w.iter().map(String::as_str).collect();
            for sg in segment(&refs) {
                eprintln!("CL seg {l:?}: words {:?} segs {:?}", sg.words, sg.segments.iter().map(|x| (x.span.clone(), x.verb.clone(), x.form, x.readings.len())).collect::<Vec<_>>());
            }
            for c in simple_clauses(l) {
                for f in frames_of(&c.group) {
                    let m = clause_message(&c, &f, &cx);
                    eprintln!("CL {l:?}: before {:?} after {:?} group {:?} -> {:?} said {:?}", c.before, c.after, c.group.lemma, m.as_ref().map(|m| m.spell().replace('\n', " ")), m.as_ref().and_then(|m| worded(m)));
                }
            }
        }
    }
}

#[cfg(test)]
mod probe_town {
    use super::*;
    use crate::english::{Engine, LanguageEngine};
    /// Prints, for each line of `PROBE` (split by `|`), whether the frame reader reads it with the town's listener and what the clause reader makes of it.
    #[test]
    #[ignore]
    fn town_lines() {
        let cx = LanguageContext::everything();
        for l in std::env::var("PROBE").unwrap_or_default().split('|') {
            let a = Engine.analyze(l, &cx);
            let has = a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell().replace('\n', " "));
            eprintln!("TL {l:?}: direct {} message {:?}", direct(l, &cx).is_some(), has);
            if let Some(r) = a.readings.first() {
                let old = reading_to_mcl(r).0;
                eprintln!("TL   old message says {:?}", worded(&old));
            }
            for c in simple_clauses(l) {
                for f in frames_of(&c.group) {
                    let m = clause_message(&c, &f, &cx);
                    if m.is_none() {
                        let o = clause_message_open(&c, &f, &cx);
                        eprintln!("TL   open {:?} invalid {:?}", o.as_ref().map(|m| m.spell().replace('\n', " ")), o.as_ref().map(|m| m.validate()));
                    }
                    if let Some(m) = m.as_ref() {
                        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
                        for item in 0..2u8 {
                            eprintln!("TL   town voice item {item}: {:?}", say_set(m, &who, Style { contract: true }, crate::english::Register::Plain, &Setting { item, ..Setting::default() }).ok());
                        }
                    }
                    eprintln!("TL   clause before {:?} after {:?} -> {:?} said {:?}", c.before, c.after, m.as_ref().map(|m| m.spell().replace('\n', " ")), m.as_ref().and_then(|m| worded(m)));
                }
            }
        }
    }
}

#[cfg(test)]
mod probe_adopt {
    use super::*;
    use crate::english::{read, Engine, LanguageEngine};

    /// A probe (`PROBE` lines split by `|`): the older reading's message, what the composer says of it, the frame message.
    #[test]
    #[ignore = "a probe"]
    fn probe_adopt() {
        let cx = LanguageContext::everything();
        for l in std::env::var("PROBE").unwrap_or_default().split('|') {
            let old = read::analyze_piece(l, &cx);
            let a = Engine.analyze(l, &cx);
            let Some(r) = old.readings.first() else { println!("PA {l:?}: no old reading; analyze: {:?}", a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell().replace('\n', " "))); continue };
            let (m, lost) = reading_to_mcl(r);
            println!("PA {l:?}\n   old   {} lost {:?}\n   said  {:?}\n   unknown {:?} unsupp {:?}\n   frame {:?}", m.spell().replace('\n', " "), lost.0, worded(&m), a.unknown, a.unsupported, a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell().replace('\n', " ")));
        }
    }
}
