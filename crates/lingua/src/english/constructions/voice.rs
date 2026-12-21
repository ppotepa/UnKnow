//! The town's voice (packet 4L11): the setting of a speaker (a variant of the greeting, a second word
//! for an item, the part of the day, the name of the person spoken to) and the wording of the bare
//! acts that the town has always said, as data by register. Nothing here changes a fact: only how
//! the speaker words it.

use super::Piece;
use crate::english::{Daypart, Register};
use crate::mcl::legend;
use crate::mcl::{Act, Ent, Message, Node, Role};
use std::cell::RefCell;

/// How a speaker words things that the message leaves open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Setting {
    /// 0 the usual greeting; 1 "greetings"; 2 "hello"; 3 "hey".
    pub greeting: u8,
    /// Odd: the second word of an item that has one (timber).
    pub item: u8,
    /// The part of the day, for greetings and farewells.
    pub daypart: Option<Daypart>,
    /// The name of the person spoken to.
    pub addressee: Option<String>,
    /// The speaker's own turns of phrase (packet OD); all zeros is the plain wording.
    pub idiom: Idiom,
    /// The speaker's language profile (6L3); the default is the full speaker.
    pub profile: crate::mcl::profile::Profile,
    /// The place where the line is said (`LanguageContext::here`): that place is "here", any other "there".
    pub here: Option<u32>,
}

/// A speaker's idiolect: an index for each of the places where a wording is the speaker's own. Zero is
/// the usual wording everywhere; the wordings are read by the reader (`idiom_wordings_read_back`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Idiom {
    /// A filler before a statement: 0 none, 1 "well", 2 "hm", 3 "um", 4 "er".
    pub opener: u8,
    /// A word for yes (plain and warm speech): 0 "yes", 1 "sure", 2 "of course", 3 "certainly", 4 "agreed".
    pub yes: u8,
    /// A word for no: 0 "no", 1 "nope", 2 "no thanks", 3 "no way", 4 "not really".
    pub no: u8,
    /// A way to thank: 0 "thank you", 1 "thanks", 2 "thanks a lot", 3 "thank you kindly", 4 "many thanks".
    pub thanks: u8,
    /// A way to take leave: 0 "goodbye", 1 "bye", 2 "take care", 3 "farewell", 4 "see you", 5 "so long".
    pub farewell: u8,
    /// 1: the speaker hedges as "I believe" where the plain wording says "I think".
    pub hedge: u8,
}

/// How many wordings each place of an idiom has.
pub const IDIOM_SIZES: [u8; 6] = [5, 5, 5, 5, 6, 2];

const OPENERS: [&str; 5] = ["", "well", "hm", "um", "er"];
const YES: [&str; 5] = ["yes", "sure", "of course", "certainly", "agreed"];
const NO: [&str; 5] = ["no", "nope", "no thanks", "no way", "not really"];
const THANKS: [&str; 5] = ["thank you", "thanks", "thanks a lot", "thank you kindly", "many thanks"];
const FAREWELLS: [&str; 6] = ["goodbye", "bye", "take care", "farewell", "see you", "so long"];

impl Idiom {
    /// The filler said before a statement, if the speaker has one.
    pub fn opener_word(&self) -> Option<&'static str> {
        OPENERS.get(self.opener as usize).copied().filter(|w| !w.is_empty())
    }
}

thread_local! {
    static CURRENT: RefCell<Option<Setting>> = const { RefCell::new(None) };
}

/// The setting of the line being composed, if the speaker has one.
pub(super) fn current() -> Option<Setting> {
    CURRENT.with(|c| c.borrow().clone())
}

/// Runs `f` with `set` as the setting of the line.
pub(super) fn with<T>(set: &Setting, f: impl FnOnce() -> T) -> T {
    let before = CURRENT.with(|c| c.replace(Some(set.clone())));
    let out = f();
    CURRENT.with(|c| *c.borrow_mut() = before);
    out
}

/// The second word of an item, for an odd item variant.
pub(super) fn synonym(c: &'static str) -> Option<&'static str> {
    match c {
        "wood" => Some("timber"),
        _ => None,
    }
}

/// Safe synonym pairs `(primary_singular, alt_singular)` whose `alt` and `alt_pl` exist in
/// `english::lexicon::LEX` (or are mass nouns counted with a unit) and read back to the exact
/// same MCL concept.
pub const SAFE_SYNONYMS: &[(&str, &str)] = &[
    ("inn", "tavern"),
    ("shop", "store"),
    ("child", "kid"),
    ("road", "path"),
    ("builder", "carpenter"),
    ("guard", "warden"),
    ("plank", "board"),
    ("wood", "timber"),
    ("town", "village"),
    ("home", "house"),
];

/// Deterministic per-speaker word choice for a primary noun lemma:
/// - First, if `set.item % 2 == 1` and `synonym(lemma)` is `Some(w)`, keep returning `w` (backward compatibility).
/// - Else, if `set.profile.seed != 0` and `set.profile.vocabulary >= 600` (B1+ / native speakers):
///   compute a pure deterministic hash of `(set.profile.seed, lemma.as_bytes())` (`kernel::Hash64`),
///   and ~35% of speakers (`hash % 100 < 35`) consistently pick the `alt` word from `SAFE_SYNONYMS` for that concept.
/// - When `set.profile.seed == 0` (the default `Setting::default()`), returns `lemma` unchanged so zero existing golden/bench lines move.
pub fn speaker_word(lemma: &'static str, set: &Setting) -> &'static str {
    if set.item % 2 == 1 {
        if let Some(w) = synonym(lemma) {
            return w;
        }
    }
    if set.profile.seed != 0 && set.profile.vocabulary >= 600 {
        if let Some((_, alt)) = SAFE_SYNONYMS.iter().find(|(p, _)| *p == lemma) {
            let h = kernel::Hash64::new().u64(set.profile.seed).bytes(lemma.as_bytes()).finish();
            if h % 100 < 35 {
                return alt;
            }
        }
    }
    lemma
}

/// A number as digits with a life as long as the program: a few distinct prices are ever met.
pub(super) fn digits(n: u32) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<HashMap<u32, &'static str>>> = OnceLock::new();
    let mut t = TABLE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    t.entry(n).or_insert_with(|| Box::leak(n.to_string().into_boxed_str()))
}

/// "on day 60": a day above twelve, in digits.
pub(super) fn day_in_digits(n: u64) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<HashMap<u64, &'static str>>> = OnceLock::new();
    let mut t = TABLE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    t.entry(n).or_insert_with(|| Box::leak(format!("on day {n}").into_boxed_str()))
}

fn pick(reg: Register, plain: &'static str, warm: &'static str, polite: &'static str, curt: &'static str) -> &'static str {
    match reg {
        Register::Plain => plain,
        Register::Warm => warm,
        Register::Polite => polite,
        Register::Curt => curt,
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn greeting_for(d: Daypart) -> &'static str {
    match d {
        Daypart::Morning => "good morning",
        Daypart::Day => "good day",
        Daypart::Evening | Daypart::Night => "good evening",
    }
}

fn ev_of(m: &Message) -> Option<(&'static str, &[(Role, crate::mcl::NodeId)])> {
    match m.nodes.first() {
        Some(Node::Ev { attrs, .. }) if attrs.negative => Some(("Not", &[])),
        Some(Node::Ev { concept, roles, .. }) => Some((legend::name_of(*concept), roles)),
        Some(Node::Op { .. }) => Some(("Op", &[])),
        _ => None,
    }
}

fn role_ent(m: &Message, roles: &[(Role, crate::mcl::NodeId)], r: Role) -> Option<Ent> {
    let id = roles.iter().find(|(k, _)| *k == r)?.1;
    match m.nodes.get(id.0 as usize) {
        Some(Node::En(e)) => Some(e.clone()),
        _ => None,
    }
}

/// The line of a bare act in the voice, as a sentence with its mark: none when the voice has
/// nothing of its own for the message.
pub(super) fn bare(m: &Message, reg: Register, set: &Setting) -> Option<Piece> {
    let mark = |s: &str, bang: bool| Piece::Text(format!("{}{}", cap(s), if bang { '!' } else { '.' }));
    let warm = reg == Register::Warm;
    let ev = ev_of(m);
    let text = |s: &'static str| Some(Piece::Text(s.to_string()));
    match (m.act, ev.as_ref()) {
        (Act::Greet, Some(("Meet", roles))) if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) => {
            Some(mark(pick(reg, "nice to meet you", "nice to meet you", "pleased to meet you", "nice to meet you"), warm))
        }
        (Act::Greet, Some(("See", roles))) if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) => {
            Some(mark(pick(reg, "long time no see", "good to see you", "nice to see you", "long time no see"), warm))
        }
        (Act::Greet, None) => {
            let name = set.addressee.as_deref();
            let form = match set.greeting {
                1 => Some("greetings"),
                2 => Some("hello"),
                3 => Some("hey"),
                _ => None,
            };
            let with_name = |w: &str| match name {
                Some(n) => format!("{w}, {n}"),
                None => w.to_string(),
            };
            Some(match reg {
                Register::Curt => mark("hi", false),
                _ if form.is_some() => {
                    let w = form.unwrap_or("hello");
                    if warm { mark(&with_name(w), true) } else { mark(w, false) }
                }
                Register::Warm => mark(&with_name(set.daypart.map_or("hello", greeting_for)), true),
                _ if set.daypart.is_some() => mark(set.daypart.map_or("hello", greeting_for), false),
                Register::Polite => mark("good day", false),
                _ => mark("hello", false),
            })
        }
        (Act::Farewell, None) => Some(mark(
            match reg {
                Register::Curt => "bye",
                _ if set.daypart == Some(Daypart::Night) => "good night",
                Register::Polite => match set.idiom.farewell {
                    // A polite leave-taking keeps to the courteous words of the speaker's own.
                    f @ (2 | 3 | 5) => FAREWELLS[f as usize],
                    1 | 4 => "goodbye",
                    _ => "farewell",
                },
                Register::Plain | Register::Warm if set.idiom.farewell != 0 => FAREWELLS.get(set.idiom.farewell as usize).copied().unwrap_or("goodbye"),
                _ => "goodbye",
            },
            warm,
        )),
        (Act::Thank, None) if set.idiom.thanks != 0 && matches!(reg, Register::Plain | Register::Warm) => {
            Some(mark(THANKS.get(set.idiom.thanks as usize).copied().unwrap_or("thank you"), warm))
        }
        (Act::Thank, None) if matches!(set.idiom.thanks, 3 | 4) && reg == Register::Polite => {
            Some(mark(THANKS[set.idiom.thanks as usize], false))
        }
        (Act::Thank, None) => Some(mark(pick(reg, "thank you", "thank you so much", "thank you very much", "thanks"), warm)),
        (Act::Praise, None) => Some(mark(pick(reg, "well done", "well done", "very well done", "good job"), warm)),
        (Act::Apologise, None) => Some(mark(pick(reg, "sorry", "I am so sorry", "I am very sorry", "sorry"), false)),
        (Act::Accept, Some(("Sell", roles))) if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) => {
            Some(mark(pick(reg, "done", "here you are", "here you are", "done"), false))
        }
        (Act::Accept, None) if reg == Register::Plain && set.idiom.yes != 0 => Some(mark(YES.get(set.idiom.yes as usize).copied().unwrap_or("yes"), false)),
        (Act::Accept, None) => Some(mark(pick(reg, "yes", "yes, gladly", "yes of course", "ok"), false)),
        (Act::Refuse, None) if reg == Register::Plain && set.idiom.no != 0 => Some(mark(NO.get(set.idiom.no as usize).copied().unwrap_or("no"), false)),
        (Act::Refuse, None) if reg == Register::Polite && set.idiom.no != 0 => {
            Some(mark(["no thanks", "no thanks", "no thank you", "no thank you", "no thanks"][set.idiom.no as usize % 5], false))
        }
        (Act::Refuse, None) => Some(mark(pick(reg, "no", "no thank you", "no thanks", "no"), false)),
        (Act::Clarify, None) => {
            let w = pick(reg, "what do you mean", "pardon", "sorry, what do you mean", "what");
            Some(Piece::Text(format!("{}?", cap(w))))
        }
        (Act::Exclaim, Some(("Aid", roles)))
            if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) && role_ent(m, roles, Role::Recipient) == Some(Ent::Addressee) =>
        {
            Some(mark(pick(reg, "you are welcome", "my pleasure", "you are very welcome", "no problem"), warm))
        }
        (Act::Exclaim, None) => text("Oh!"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::adapt::{reading_to_mcl, to_legend};
    use crate::english::compose::Style;
    use crate::english::constructions::{nobody, say_set, Who};
    use crate::english::lexicon;
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    use crate::mcl::profile::{Level, Profile};

    fn setting_with(seed: u64, vocabulary: u16) -> Setting {
        Setting {
            profile: Profile { seed, vocabulary, ..Profile::default() },
            ..Setting::default()
        }
    }

    #[test]
    fn default_seed_zero_changes_no_word() {
        let def = Setting::default();
        for &(primary, _) in SAFE_SYNONYMS {
            assert_eq!(speaker_word(primary, &def), primary);
        }
        // Legacy `item % 2 == 1` behavior is preserved when `seed == 0`.
        let odd_item = Setting { item: 1, ..Setting::default() };
        assert_eq!(speaker_word("wheat", &odd_item), "wheat");
        assert_eq!(speaker_word("flour", &odd_item), "flour");
        assert_eq!(speaker_word("wood", &odd_item), "timber");
        assert_eq!(speaker_word("inn", &odd_item), "inn");
    }

    #[test]
    fn personal_synonym_is_stable_for_one_speaker_and_varies_across_speakers() {
        for &(primary, alt) in SAFE_SYNONYMS {
            let mut saw_primary = false;
            let mut saw_alt = false;
            for seed in 1..=50u64 {
                let b1 = setting_with(seed, 600);
                let first = speaker_word(primary, &b1);
                let second = speaker_word(primary, &b1);
                assert_eq!(first, second, "choice must be stable for {primary} seed {seed}");
                if first == primary {
                    saw_primary = true;
                } else if first == alt {
                    saw_alt = true;
                } else {
                    panic!("unexpected word {first} for {primary}");
                }
                // A1/A2 learners (`vocabulary < 600`) always use the primary word.
                let a2 = setting_with(seed, Profile::at(Level::A2).vocabulary);
                assert_eq!(speaker_word(primary, &a2), primary, "A2 must stay primary for {primary}");
                let a1 = setting_with(seed, Profile::at(Level::A1).vocabulary);
                assert_eq!(speaker_word(primary, &a1), primary, "A1 must stay primary for {primary}");
            }
            assert!(saw_primary, "never saw primary {primary} across seeds 1..=50");
            assert!(saw_alt, "never saw alt {alt} across seeds 1..=50");
        }
    }

    fn seed_for_alt(primary: &'static str, alt: &'static str) -> u64 {
        (1..=500u64)
            .find(|&seed| speaker_word(primary, &setting_with(seed, 1000)) == alt)
            .unwrap_or_else(|| panic!("no seed in 1..=500 picks {alt} for {primary}"))
    }

    fn parsed_theme_concepts(text: &str) -> Vec<crate::mcl::Concept> {
        let a = Engine.analyze(text, &LanguageContext::everything());
        assert!(a.unknown.is_empty(), "{text:?} had unknown words: {:?}", a.unknown);
        assert!(a.unsupported.is_none(), "{text:?} was unsupported: {:?}", a.unsupported);
        let r = a.readings.first().unwrap_or_else(|| panic!("{text:?} gave no reading"));
        let (msg, _) = reading_to_mcl(r);
        msg.nodes
            .iter()
            .filter_map(|n| match n {
                Node::En(Ent::Desc { concept, .. }) => Some(*concept),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn every_personal_synonym_singular_and_plural_reads_back_to_same_mcl() {
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &nobody };
        let style = Style { contract: true };
        for &(primary, alt) in SAFE_SYNONYMS {
            let (e_concept, is_plural) = lexicon::lookup(primary)
                .noun
                .unwrap_or_else(|| panic!("{primary} missing from LEX"));
            assert!(!is_plural, "{primary} should be singular");
            let mcl_concept = to_legend(e_concept).unwrap_or_else(|| panic!("{primary} has no legend concept"));
            let concept_name = legend::name_of(mcl_concept);
            let set = setting_with(seed_for_alt(primary, alt), 1000);
            let is_person = lexicon::is_person(e_concept);
            let (verb, role) = if is_person { ("Meet", "patient") } else { ("See", "theme") };

            // Definite singular: "I see the <alt>." / "I meet the <alt>."
            let m_sg = Message::parse(&format!(
                "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {verb} agent:n1 {role}:n2 | n1 En speaker | n2 En D {concept_name} given"
            ))
            .unwrap();
            let text_sg = say_set(&m_sg, &who, style, Register::Plain, &set).unwrap();
            assert!(
                text_sg.contains(alt),
                "expected {alt:?} in singular {text_sg:?} for {primary}"
            );
            let back_sg = parsed_theme_concepts(&text_sg);
            assert!(
                back_sg.contains(&mcl_concept),
                "singular {text_sg:?} did not read back to {concept_name}; got {back_sg:?}"
            );

            // Indefinite singular: "I see a/an <alt>." (or "I see <alt>." for mass nouns).
            let m_indef = Message::parse(&format!(
                "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {verb} agent:n1 {role}:n2 | n1 En speaker | n2 En D {concept_name}"
            ))
            .unwrap();
            let text_indef = say_set(&m_indef, &who, style, Register::Plain, &set).unwrap();
            assert!(
                text_indef.contains(alt),
                "expected {alt:?} in indefinite {text_indef:?} for {primary}"
            );
            let back_indef = parsed_theme_concepts(&text_indef);
            assert!(
                back_indef.contains(&mcl_concept),
                "indefinite {text_indef:?} did not read back to {concept_name}; got {back_indef:?}"
            );

            // Plural / counted: "I see two <alts>." (or "I see two measures/pieces of <alt>." for mass nouns).
            let m_pl = Message::parse(&format!(
                "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {verb} agent:n1 {role}:n2 | n1 En speaker | n2 En D {concept_name} x2"
            ))
            .unwrap();
            let text_pl = say_set(&m_pl, &who, style, Register::Plain, &set).unwrap();
            assert!(
                text_pl.contains(alt),
                "expected {alt:?} in plural {text_pl:?} for {primary}"
            );
            let back_pl = parsed_theme_concepts(&text_pl);
            assert!(
                back_pl.contains(&mcl_concept),
                "plural {text_pl:?} did not read back to {concept_name}; got {back_pl:?}"
            );
        }
    }
}
