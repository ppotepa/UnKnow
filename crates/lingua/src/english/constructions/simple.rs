//! The mapping of one proposition to a clause plan (packet 4L7). See the module notes of
//! [`super`] for the rules; the shapes of the acts are the table [`super::shapes`].

use super::register::{fill, formula, sentence_text, template};
use super::{joined, shapes, Gap, Kind, Piece, Shape, Who};
use crate::english::compose::Style;
use crate::english::entry::{ENTRIES, VERB_OVERLAY};
use crate::english::frames::{valency, Comp};
use crate::english::irregular::UNCOUNTABLE;
use crate::english::morph::Cat;
use crate::english::noungroup::choose_pronoun;
use crate::english::order::clause_words;
use crate::english::plan::{
    AdjunctKind, Arg, Case, Clause, ClauseType, Det, Function, Modal, NounGroup, NounHead, Number, Person, Prep,
    Pronoun, Tense, VerbGroup,
};
use crate::english::Register;
use crate::mcl::legend;
use crate::mcl::{Act, Aspect, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense as MTense};

mod acts;
pub(super) use self::acts::construct;
pub(super) use self::acts::check_certainty;
use self::acts::assert_shape;
mod nodes;
mod clauses;
pub(in crate::english) use self::clauses::with_recipient_after_to;

/// The adjectives of needs and feelings, which the lexicon holds without a concept.
const FEELING_WORDS: [(&str, &str); 6] = [
    ("Hunger", "hungry"),
    ("Rest", "tired"),
    ("Joy", "happy"),
    ("Fear", "afraid"),
    ("Sadness", "sad"),
    ("Anger", "angry"),
];

/// A time said in a word or two: the legend's name and the words.
const TIME_WORDS: [(&str, &str); 14] = [
    ("Today", "today"),
    ("Tomorrow", "tomorrow"),
    ("Yesterday", "yesterday"),
    ("Earlier", "earlier"),
    ("Morning", "in the morning"),
    ("Evening", "in the evening"),
    ("Night", "at night"),
    ("Noon", "at noon"),
    ("Spring", "in spring"),
    ("Summer", "in summer"),
    ("Autumn", "in autumn"),
    ("Winter", "in winter"),
    // a frequency (docs/lingua.md 19.6)
    ("Often", "often"),
    ("Daily", "every day"),
];

/// "on day one" to "on day twelve".
const DAY_WORDS: [&str; 13] = word_list!(SIMPLE_DAY_WORDS);

/// "Nothing much.": a sure assertion of nothing (a bare `Assert`, its one node unknown, no source), the
/// answer to "What's new?" when nothing is held (4S6). "I don't know." is the same with `DontKnow`.
/// "until tomorrow": the time word with "until" before it, with a life as long as the program (a few are met).
fn until_word(w: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let mut t = TABLE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    t.entry(w).or_insert_with(|| Box::leak(format!("until {w}").into_boxed_str()))
}

/// The one proposition of a message: its event, and whether a `Not` stands over it.
struct Prop {
    id: NodeId,
    negated: bool,
}

/// What a node gives a role.
pub(super) enum Got {
    /// Nothing is said of it.
    Skip,
    /// The role asks for it.
    Asked,
    /// A noun group or pronoun.
    Arg(Arg),
}

/// The building of one clause from a message.
pub(super) struct B<'a> {
    pub(super) m: &'a Message,
    pub(super) who: &'a Who<'a>,
}

fn placeholder() -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Noun("?"),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    })
}

/// The "there" of an existential, agreeing in number with what exists.
fn there(number: Number) -> Arg {
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Noun(super::super::noungroup::THERE), number, quantity: None, of: None, relative: None, and: None })
}

fn bare_noun(lemma: &'static str) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Noun(lemma),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    })
}

/// The asked argument with a word that goes with the question word: "how far", "how long".
fn placeholder_word(word: &'static str) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Noun(word),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    })
}

fn named_arg(name: String) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None, adjectives: Vec::new(), head: NounHead::Name(name),
        number: Number::Singular, quantity: None, of: None, relative: None,
        and: None,
    })
}

fn pronoun_arg(p: Pronoun) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Pronoun(p),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    })
}

/// The lemma of a verb concept: the first verb of the lexicon that has it, a verb the overlay names after the others.
pub(super) fn verb_lemma(c: Concept) -> Option<&'static str> {
    let has = |e: &&crate::english::entry::Entry| e.cat == Cat::Verb && e.concept == Some(c);
    ENTRIES.iter().find(has).or_else(|| VERB_OVERLAY.iter().find(has)).map(|e| e.lemma)
}

/// The lemma of a noun concept; with a count, a countable noun is preferred ("loaf" for "bread").
fn noun_lemma(c: Concept, counted: bool) -> Option<&'static str> {
    let mut nouns = ENTRIES.iter().filter(|e| e.cat == Cat::Noun && e.concept == Some(c));
    if counted {
        if let Some(e) = ENTRIES.iter().find(|e| e.cat == Cat::Noun && e.concept == Some(c) && !UNCOUNTABLE.contains(&e.lemma)) {
            return Some(e.lemma);
        }
    }
    nouns.next().map(|e| e.lemma)
}

/// A kind spoken of as a kind: the bare plural ("dragons"), or one of them ("a dragon").
fn kind_group(c: Concept, one: bool) -> Result<NounGroup, Gap> {
    let lemma = noun_lemma(c, true).ok_or(Gap::NoWord(c))?;
    Ok(NounGroup {
        det: if one { Det::A } else { Det::None },
        adjectives: Vec::new(),
        head: NounHead::Noun(lemma),
        number: if one { Number::Singular } else { Number::Plural },
        quantity: None,
        of: None,
        relative: None,
        and: None,
    })
}

/// The adjective of a quality, need or feeling.
pub(super) fn adjective(c: Concept) -> Option<&'static str> {
    if let Some(e) = ENTRIES.iter().find(|e| e.cat == Cat::Adj && e.concept == Some(c)) {
        return Some(e.lemma);
    }
    let name = legend::name_of(c);
    FEELING_WORDS.iter().find(|(n, _)| *n == name).map(|(_, w)| *w)
}

/// Whether a concept is a compass direction of the map: a place said as "the east", reached "to the east".
pub(super) fn is_direction(c: Concept) -> bool {
    matches!(legend::name_of(c), "North" | "East" | "South" | "West")
}

/// The preposition of a place: "on the table", "in the town", "at the inn", "in the east".
fn place_prep(c: Concept) -> Prep {
    if is_direction(c) {
        // one rule for the four: "in the north", "in the east" (the region of the map)
        return Prep::In;
    }
    match legend::name_of(c) {
        "Table" | "Shelf" | "Counter" | "Bench" | "Altar" | "Anvil" | "Coast" => Prep::On,
        "Chest" | "Barrel" | "Basket" | "Bowl" | "Cup" | "Bag" | "Crate" | "Town" | "Forest" | "Field" | "Room"
        | "Square" | "River" | "Home" | "North" => Prep::In,
        _ => Prep::At,
    }
}

/// Whether the verb has a pattern with no complement at all ("eat", "go").
fn intransitive(lemma: &str) -> bool {
    valency(lemma).is_some_and(|v| v.patterns.iter().any(|p| p.comps.is_empty()))
}

/// The preposition a complement of the valency stands for.
fn comp_prep(c: Comp) -> Option<Prep> {
    Some(match c {
        Comp::PpTo => Prep::To,
        Comp::PpFor => Prep::For,
        Comp::PpAbout => Prep::About,
        Comp::PpFrom => Prep::From,
        Comp::PpWith => Prep::With,
        Comp::PpAt => Prep::At,
        Comp::PpIn => Prep::In,
        Comp::PpOn => Prep::On,
        _ => return None,
    })
}

/// The preposition the valency of a verb gives a role that it never takes as a plain noun phrase ("wait for Vad", "trade
/// with the farmer"); none where a pattern has the role as an object, or as no preposition at all.
pub(super) fn role_prep(lemma: &str, role: Role) -> Option<Prep> {
    let mut prep = None;
    for p in valency(lemma)?.patterns {
        for (c, r) in p.comps.iter().zip(p.roles) {
            if *r != role {
                continue;
            }
            match c {
                Comp::Np | Comp::Np2 => return None,
                c => prep = prep.or_else(|| comp_prep(*c)),
            }
        }
    }
    prep
}

/// Whether a pattern of the verb has the role as a noun phrase after it ("She earns ten coins").
pub(super) fn takes_object(lemma: &str, role: Role) -> bool {
    valency(lemma).is_some_and(|v| v.patterns.iter().any(|p| p.comps.iter().zip(p.roles).any(|(c, r)| *r == role && matches!(c, Comp::Np | Comp::Np2))))
}

/// Whether a pattern of the verb has a that-clause for the role ("I believe that he is honest").
pub(super) fn takes_that(lemma: &str, role: Role) -> bool {
    valency(lemma).is_some_and(|v| v.patterns.iter().any(|p| p.comps.iter().zip(p.roles).any(|(c, r)| *r == role && *c == Comp::That)))
}

/// Whether the quality of a clause is a person or a trade: "the mayor".
fn who_is_asked(b: &B, quality: Option<NodeId>) -> bool {
    match quality.and_then(|q| b.node(q)) {
        Some(Node::En(Ent::Desc { concept, .. })) => {
            matches!(legend::get(*concept).map(|e| e.class), Some(legend::Class::Person | legend::Class::Trade))
        }
        _ => false,
    }
}

/// The pronoun of a tag for the subject node of an event (6L1, the tag question): "I", "you", "he", "she", "it", "they".
fn tag_pronoun(b: &B, id: NodeId) -> Result<&'static str, Gap> {
    let sex = |e: &Ent| match (b.who.sex)(e) {
        Some(true) => Ok("he"),
        Some(false) => Ok("she"),
        None => Err(Gap::Unsupported("a tag for a person of unknown sex")),
    };
    match b.node(id) {
        Some(Node::En(Ent::Speaker)) => Ok("I"),
        Some(Node::En(Ent::Addressee)) => Ok("you"),
        Some(Node::En(e @ (Ent::Person(_) | Ent::Record(_) | Ent::Name(_)))) => sex(e),
        Some(Node::En(Ent::Place(_) | Ent::Thing(_))) => Ok("it"),
        Some(Node::En(Ent::Desc { concept, count, .. })) => {
            if count.is_some_and(|n| n > 1) {
                Ok("they")
            } else if matches!(legend::get(*concept).map(|e| e.class), Some(legend::Class::Person | legend::Class::Trade)) {
                Err(Gap::Unsupported("a tag for a person by description"))
            } else {
                Ok("it")
            }
        }
        _ => Err(Gap::Unsupported("a tag for a subject that is not an entity")),
    }
}

/// "The bridge was built last year, wasn't it?" (6L1, row "tag question with a past passive"): the statement, then the
/// auxiliary of its verb group, negated when the statement is positive and the other way round, and the subject's
/// pronoun. An `AskIf` with the certainty `Guess` (the decision table says `Likely`, which the legend does not have).
fn tag_question(b: &B, p: &Prop, style: Style) -> Result<String, Gap> {
    let clause = b.clause(p.id, p.negated, &assert_shape()?)?;
    let Some(Node::Ev { concept, roles, .. }) = b.node(p.id) else {
        return Err(Gap::Unsupported("a tag for something that is not an event"));
    };
    // the subject of a passive (an agent nobody names) is what is done to: "The bridge was built, wasn't it?"
    let passive = roles.iter().any(|(r, id)| *r == Role::Agent && matches!(b.node(*id), Some(Node::En(Ent::Unknown))));
    let role = if matches!(legend::name_of(*concept), "Be" | "Cost") {
        Role::Theme
    } else if passive {
        if roles.iter().any(|(r, _)| *r == Role::Patient) { Role::Patient } else { Role::Theme }
    } else {
        Role::Agent
    };
    let Some((_, subject)) = roles.iter().find(|(r, _)| *r == role) else {
        return Err(Gap::Unsupported("a tag for an event with no subject"));
    };
    let pron = tag_pronoun(b, *subject)?;
    let v = &clause.verb;
    let first = pron == "I";
    let third = matches!(pron, "he" | "she" | "it");
    let past = v.tense == Tense::Past;
    // the auxiliary and whether it takes "not" as it is
    let aux: String = if let Some(m) = &v.modal {
        match m {
            Modal::Can => "can",
            Modal::Could => "could",
            Modal::Must => "must",
            Modal::Should => "should",
            Modal::Would => "would",
            Modal::May | Modal::Might => return Err(Gap::Unsupported("a tag after may or might")),
        }
        .to_string()
    } else if v.tense == Tense::Future {
        "will".to_string()
    } else if v.passive || v.progressive || v.lemma == "be" {
        match (past, first, third, pron) {
            (true, true, _, _) | (true, _, true, _) => "was",
            (true, ..) => "were",
            (false, true, _, _) => "am",
            (false, _, true, _) => "is",
            _ => "are",
        }
        .to_string()
    } else if v.perfect {
        if past { "had" } else if third { "has" } else { "have" }.to_string()
    } else if past {
        "did".to_string()
    } else if third {
        "does".to_string()
    } else {
        "do".to_string()
    };
    let negate = !v.negative;
    let tag = match (negate, style.contract) {
        (false, _) => format!("{aux} {pron}"),
        (true, true) => match aux.as_str() {
            "will" => format!("won't {pron}"),
            "can" => format!("can't {pron}"),
            "am" => format!("aren't {pron}"),
            a => format!("{a}n't {pron}"),
        },
        (true, false) => format!("{aux} {pron} not"),
    };
    let mut words = clause_words(&clause).map_err(Gap::Unsupported)?;
    if let Some(last) = words.last_mut() {
        last.push(',');
    }
    words.push(format!("{tag}?"));
    Ok(sentence_text(&words.join(" "), style.contract))
}
