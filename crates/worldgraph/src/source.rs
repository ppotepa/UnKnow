//! The files of the world as they are written by hand, read and checked (world/FORMAT.md).
//!
//! Only `std`, and no other module of the crate: the build script reads this same file, so a
//! mistake in a data file stops the build and names its file and line.

use std::collections::BTreeMap;
use std::fmt;

/// Where something is written: the index of the file in [`Source::files`], and the line from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct At {
    pub file: u16,
    pub line: u32,
}

/// One mistake in a data file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub line: u32,
    pub text: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimKind {
    /// One value at a time, ordered from the least to the most.
    Scale,
    /// One value at a time, in no order.
    Choice,
    /// Any number of values, any word.
    Feature,
    /// A mark with no value.
    Flag,
}

/// What `has:` may say: a dimension and, for a scale or a choice, its values.
#[derive(Clone, Debug)]
pub struct Dim {
    pub name: String,
    pub kind: DimKind,
    pub values: Vec<String>,
    pub at: At,
}

/// A link from one concept to another, with the kinds it may start from and point to.
#[derive(Clone, Debug)]
pub struct Relation {
    pub name: String,
    pub from: Vec<String>,
    pub to: Vec<String>,
    /// The dimension a link also describes the concept in: `lives_in: cave` gives `lives:cave`.
    pub dim: String,
    /// It holds both ways: written in one entry, said of both.
    pub mutual: bool,
    pub at: At,
}

/// A whole number the game counts with (`coins: 12`), or a yes or no (`opens: yes`), and the kinds
/// that may have it. A concept has its kind's number unless its entry gives another.
#[derive(Clone, Debug)]
pub struct Number {
    pub name: String,
    pub yesno: bool,
    pub of: Vec<String>,
    pub at: At,
}

/// What people say of a number: a thing of 30 to 99 coins is dear. The dimension is made from the
/// number, so no entry writes it.
#[derive(Clone, Debug)]
pub struct Band {
    pub dim: String,
    pub number: String,
    pub steps: Vec<Step>,
    pub at: At,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub value: String,
    pub from: u32,
    pub to: u32,
    pub weight: u8,
}

/// What the game's code calls something the files describe: one line of a game file.
#[derive(Clone, Debug)]
pub struct GameName {
    /// The list the code keeps the name in: legend, thing, item ...
    pub list: String,
    pub name: String,
    /// A concept, or a feature for a quality (`size:big`). `None`: the code keeps it to itself.
    pub target: Option<String>,
    pub at: At,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub rel: String,
    pub to: String,
    pub weight: u8,
    pub at: At,
}

/// One entry of a concepts file.
#[derive(Clone, Debug)]
pub struct Concept {
    pub id: String,
    pub pack: String,
    pub parent: Option<(String, At)>,
    pub reality: Option<(String, At)>,
    /// Names it had before, so that what was saved under them is still found.
    pub was: Vec<(String, At)>,
    pub has: Vec<(String, u8, At)>,
    pub links: Vec<Link>,
    pub numbers: Vec<(String, u32, At)>,
    pub frame: Option<(String, At)>,
    pub roles: Vec<(String, String, At)>,
    pub at: At,
}

#[derive(Clone, Debug)]
pub struct Role {
    pub name: String,
    /// The kinds a filler may belong to, the likeliest first: `material|food`.
    pub ty: Vec<String>,
    /// Features one of which a candidate must have; `prefix:*` takes any value.
    pub need: Vec<String>,
}

// A closed vocabulary keeps spelling and arity checks at the pack boundary.
macro_rules! predicates {
    ($name:ident { $($word:literal => $variant:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl $name {
            fn parse(word: &str) -> Option<Self> {
                match word {
                    $($word => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

predicates! { Prerequisite {
    "broken" => Broken,
    "in_season" => InSeason,
    "alive" => Alive,
    "unwounded" => Unwounded,
    "accessible" => Accessible,
    "sick_or_wounded" => SickOrWounded,
    "dead" => Dead,
    "single" => Single,
    "unguarded" => Unguarded,
} }

predicates! { Change {
    "created" => Created,
    "consumed" => Consumed,
    "built" => Built,
    "repaired" => Repaired,
    "grown_or_gathered" => GrownOrGathered,
    "fed_and_kept" => FedAndKept,
    "gathered" => Gathered,
    "dead" => Dead,
    "meat_and_trophy" => MeatAndTrophy,
    "caught" => Caught,
    "cut" => Cut,
    "mined" => Mined,
    "safe" => Safe,
    "healthy" => Healthy,
    "calm" => Calm,
    "sated" => Sated,
    "rested" => Rested,
    "grave_dug" => GraveDug,
    "suspected" => Suspected,
    "happy" => Happy,
    "readable" => Readable,
    "remembers_wrong" => RemembersWrong,
    "welcomes_guests" => WelcomesGuests,
    "grateful" => Grateful,
} }

predicates! { RoleRelation {
    "at" => At,
    "owes" => Owes,
    "wounded_either" => WoundedEither,
    "knows" => Knows,
    "may_believe" => MayBelieve,
    "married_to" => MarriedTo,
} }

/// Role indices refer to declarations within the same frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    Owns { actor: usize, object: usize },
    Consents { actor: usize },
    State { role: usize, test: Prerequisite },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer { pub object: usize, pub from: usize, pub to: usize }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Transfer(Transfer),
    State { role: usize, change: Change },
    Relation { subject: usize, object: usize, relation: RoleRelation },
    /// The relation no longer holds between the two roles: `predicts clears owes debtor coin`.
    Clears { subject: usize, object: usize, relation: RoleRelation },
}

#[derive(Clone, Debug, Default)]
pub struct Contract {
    pub views: Vec<(String, usize, At)>,
    pub requires: Vec<Condition>,
    pub effects: Vec<Outcome>,
}

impl Contract {
    pub fn transfers(&self) -> impl Iterator<Item = &Transfer> {
        self.effects.iter().filter_map(|effect| match effect {
            Outcome::Transfer(t) => Some(t),
            _ => None,
        })
    }

    /// Hypothetical only. Ok borrows predictions, Err(Some) identifies a failed
    /// premise, and Err(None) means at least one premise could not be checked.
    pub fn evaluate(&self, mut known: impl FnMut(&Condition) -> Option<bool>) -> Result<&[Outcome], Option<&Condition>> {
        let mut complete = true;
        for premise in &self.requires {
            match known(premise) {
                Some(false) => return Err(Some(premise)),
                Some(true) => {}
                None => complete = false,
            }
        }
        if complete { Ok(&self.effects) } else { Err(None) }
    }
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub name: String,
    pub verb: String,
    pub past: String,
    pub roles: Vec<Role>,
    pub contract: Contract,
    condition_lines: Vec<At>,
    effect_lines: Vec<At>,
    pub at: At,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pos {
    Noun,
    Verb,
    Adj,
    Adv,
    Phrase,
}

impl Pos {
    pub fn parse(s: &str) -> Option<Pos> {
        Some(match s {
            "n" => Pos::Noun,
            "v" => Pos::Verb,
            "adj" => Pos::Adj,
            "adv" => Pos::Adv,
            "phr" => Pos::Phrase,
            _ => return None,
        })
    }

    pub fn code(self) -> &'static str {
        match self {
            Pos::Noun => "n",
            Pos::Verb => "v",
            Pos::Adj => "adj",
            Pos::Adv => "adv",
            Pos::Phrase => "phr",
        }
    }
}

/// One line of a words file: a word of one language, its part of speech and the concept it names.
#[derive(Clone, Debug)]
pub struct Word {
    pub lang: String,
    pub pos: Pos,
    pub lemma: String,
    /// The forms that no rule gives: a noun's plural; a verb's past, or its past and past participle.
    pub forms: Vec<String>,
    pub marks: Vec<String>,
    pub concept: String,
    pub at: At,
}

/// One line of a meanings file: what a concept means, in a few plain words.
#[derive(Clone, Debug)]
pub struct Meaning {
    pub lang: String,
    pub concept: String,
    pub text: String,
    pub at: At,
}

/// Everything the files say, in the order they say it.
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub files: Vec<String>,
    pub dims: Vec<Dim>,
    pub relations: Vec<Relation>,
    /// The roles that name the one who does an activity, in the order they are tried.
    pub doer: Vec<String>,
    pub gives: Vec<Gives>,
    pub numbers: Vec<Number>,
    pub bands: Vec<Band>,
    /// The lists of names the game's code keeps.
    pub lists: Vec<String>,
    pub concepts: Vec<Concept>,
    pub frames: Vec<Frame>,
    /// A group of activities and the frame its members follow when their entry names none.
    pub groups: Vec<(String, String, At)>,
    pub words: Vec<Word>,
    pub meanings: Vec<Meaning>,
    /// Other words people use when they tell of a concept.
    pub hints: Vec<Meaning>,
    pub game: Vec<GameName>,
    /// Language and concept of each word line that could not be read, so that the concept is not
    /// also reported as having no word.
    pub spoiled: Vec<(String, String)>,
}

/// The lines an entry has beside its links.
const LINES: [&str; 5] = ["is", "has", "reality", "frame", "was"];

/// The number of a name, for saved games: it depends on nothing but the name, so no change to the
/// files moves it (FNV-1a, 32 bits). The build refuses two names with one number.
pub fn key(name: &str) -> u32 {
    name.bytes().fold(2_166_136_261, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619))
}

/// What an activity's entry says of the concepts in its roles: `gives doer works_at place 90`.
#[derive(Clone, Debug)]
pub struct Gives {
    /// A role of the activity, `doer` for the one who does it, or `activity` for the activity itself.
    pub who: String,
    pub rel: String,
    pub what: String,
    pub weight: u8,
    /// Canonical kinds of the activity and the subject required by a conditional rule.
    pub when: Option<(String, String)>,
    pub at: At,
}

/// A link that no entry writes, because an activity already says it: the baker works at the bakery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given<'a> {
    pub who: &'a str,
    pub rel: &'a str,
    pub to: &'a str,
    pub weight: u8,
    pub act: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Schema,
    Concepts,
    Frames,
    Words,
    Meanings,
    Hints,
    Game,
}

/// What a file under `world/` is, by its path with forward slashes, and the pack and language it
/// belongs to. `None` for a file this reader does not read.
pub fn kind(path: &str) -> Option<(Kind, &str, &str)> {
    let p: Vec<&str> = path.split('/').collect();
    match p.as_slice() {
        ["schema.txt"] => Some((Kind::Schema, "", "")),
        ["packs", pack, "schema.txt"] => Some((Kind::Schema, pack, "")),
        ["packs", pack, "frames.txt"] => Some((Kind::Frames, pack, "")),
        ["packs", pack, "game.txt"] => Some((Kind::Game, pack, "")),
        ["packs", pack, "concepts", f] if f.ends_with(".txt") => Some((Kind::Concepts, pack, "")),
        ["packs", pack, lang, "words.txt"] => Some((Kind::Words, pack, lang)),
        ["packs", pack, lang, "meanings.txt"] => Some((Kind::Meanings, pack, lang)),
        ["packs", pack, lang, "hints.txt"] => Some((Kind::Hints, pack, lang)),
        _ => None,
    }
}

/// The order files are read in: the core pack first, then the others by name, each by file name.
pub fn order(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |p: &str| (kind(p).map(|k| k.1 != "core" && !k.1.is_empty()).unwrap_or(true), p.to_string());
    key(a).cmp(&key(b))
}

/// The marks a word may carry, besides `known <where>`.
pub const MARKS: [&str; 5] = ["mass", "plural", "double", "local", "old"];
pub const REALITIES: [&str; 4] = ["sim", "canon", "belief", "story"];
/// Dimensions the reader makes itself from the roles of an activity; `has:` may not use them.
pub const DERIVED: [&str; 5] = ["frame", "agent", "needs", "target", "theme"];
/// The lists of `game.txt` whose lines have a shape of their own, checked by `Source::check_shapes`:
/// a workplace, a home trade, a recipe and the order in which a cook makes the recipes. They are
/// known to the reader without a line of `schema.txt`, and their values are not concepts.
pub const SHAPED_LISTS: [&str; 4] = ["workplace", "home", "recipe", "cook"];

impl Source {
    /// Reads the files and checks them. `packs` keeps only the named packs; `None` keeps all.
    pub fn read(files: &[(&str, &str)], packs: Option<&[&str]>) -> Result<Source, Vec<Problem>> {
        let (s, mut errs) = Source::parse(files, packs);
        s.check(&mut errs);
        if errs.is_empty() {
            Ok(s)
        } else {
            Err(errs)
        }
    }

    /// Reads the files without the checks that compare them with each other. The game starts from
    /// here: the build script has checked the same files.
    /// A path is relative to `world/`, with forward slashes; files of no known kind are skipped.
    pub fn parse(files: &[(&str, &str)], packs: Option<&[&str]>) -> (Source, Vec<Problem>) {
        let mut s = Source::default();
        let mut errs: Vec<Problem> = vec![];
        let mut list: Vec<(&str, &str)> = files
            .iter()
            .copied()
            .filter(|(p, _)| match kind(p) {
                Some((_, pack, _)) => pack.is_empty() || packs.map(|w| w.contains(&pack)).unwrap_or(true),
                None => false,
            })
            .collect();
        list.sort_by(|a, b| order(a.0, b.0));
        for (path, text) in list {
            let (k, pack, lang) = kind(path).expect("kept above");
            let file = s.files.len() as u16;
            s.files.push(path.to_string());
            match k {
                Kind::Schema => s.schema(file, text, &mut errs),
                Kind::Concepts => s.entries(file, pack, text, &mut errs),
                Kind::Frames => s.frames_of(file, text, &mut errs),
                Kind::Words => s.words_of(file, lang, text, &mut errs),
                Kind::Meanings => { let l = s.told_of(file, lang, text, "a meaning is written `drought = a long time with no rain`", &mut errs); s.meanings.extend(l); }
                Kind::Hints => { let l = s.told_of(file, lang, text, "hints are written `drought = crops wither thirsty`", &mut errs); s.hints.extend(l); }
                Kind::Game => s.game_of(file, text, &mut errs),
            }
        }
        (s, errs)
    }

    fn problem(&self, at: At, text: String) -> Problem {
        Problem { file: self.files.get(at.file as usize).cloned().unwrap_or_default(), line: at.line, text }
    }

    fn schema(&mut self, file: u16, text: &str, errs: &mut Vec<Problem>) {
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            match word {
                "scale" | "choice" => {
                    let Some((name, vals)) = rest.split_once(':') else {
                        errs.push(self.problem(at, format!("`{word}` wants a name, a colon and its values: `{word} size: small big`")));
                        continue;
                    };
                    let values: Vec<String> = vals.split_whitespace().map(String::from).collect();
                    if values.len() < 2 {
                        errs.push(self.problem(at, format!("`{}` needs at least two values", name.trim())));
                    }
                    let kind = if word == "scale" { DimKind::Scale } else { DimKind::Choice };
                    self.dims.push(Dim { name: name.trim().to_string(), kind, values, at });
                }
                "feature" | "flag" => {
                    let kind = if word == "feature" { DimKind::Feature } else { DimKind::Flag };
                    for name in rest.split_whitespace() {
                        self.dims.push(Dim { name: name.to_string(), kind, values: vec![], at });
                    }
                }
                "relation" | "mutual" => {
                    let (sig, dim) = rest.split_once(" as ").map(|(a, b)| (a, Some(b.trim()))).unwrap_or((rest, None));
                    let parts = sig.split_once(':').and_then(|(name, sig)| sig.split_once("->").map(|(a, b)| (name.trim(), a, b)));
                    let Some((name, a, b)) = parts else {
                        errs.push(self.problem(at, "a relation is written `relation lives_in: creature person -> place`".into()));
                        continue;
                    };
                    let list = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
                    self.relations.push(Relation { name: name.to_string(), from: list(a), to: list(b), dim: dim.unwrap_or(name).to_string(), mutual: word == "mutual", at });
                }
                "doer" => self.doer.extend(rest.split_whitespace().map(String::from)),
                "gives" => match rest.split_whitespace().collect::<Vec<_>>().as_slice() {
                    [who, rel, what, w, tail @ ..] if w.parse::<u8>().is_ok_and(|w| w <= 100) => {
                        let when = match tail {
                            [] => None,
                            ["when", "activity", "is", activity, "and", "subject", "is", subject] => Some((activity.to_string(), subject.to_string())),
                            _ => {
                                errs.push(self.problem(at, "expected `when activity is KIND and subject is KIND`".into()));
                                continue;
                            }
                        };
                        self.gives.push(Gives { who: who.to_string(), rel: rel.to_string(), what: what.to_string(), weight: w.parse().expect("read above"), when, at });
                    }
                    _ => errs.push(self.problem(at, "expected `gives SUBJECT RELATION OBJECT WEIGHT` with an optional kind condition".into())),
                },
                "number" | "yesno" => {
                    let Some((names, of)) = rest.split_once(':') else {
                        errs.push(self.problem(at, format!("`{word}` wants names, a colon and the kinds that may have them: `{word} coins: object`")));
                        continue;
                    };
                    let of: Vec<String> = of.split_whitespace().map(String::from).collect();
                    for name in names.split_whitespace() {
                        self.numbers.push(Number { name: name.to_string(), yesno: word == "yesno", of: of.clone(), at });
                    }
                }
                "band" => match band(rest, at) {
                    Some(b) => self.bands.push(b),
                    None => errs.push(self.problem(at, "what is said of a number is written `band value from coins: cheap 0-1 30, dear 30-99 70, precious 100- 90`".into())),
                },
                "list" => self.lists.extend(rest.split_whitespace().map(String::from)),
                _ => errs.push(self.problem(at, format!("`{word}` is not one of: scale, choice, feature, flag, relation, mutual, doer, gives, number, yesno, band, list"))),
            }
        }
    }

    fn entries(&mut self, file: u16, pack: &str, text: &str, errs: &mut Vec<Problem>) {
        let mut open = false;
        // the indentation of an open `frame:` line; deeper lines are its roles
        let mut frame_at: Option<usize> = None;
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim_end();
            let body = line.trim_start();
            if body.is_empty() || body.starts_with('#') {
                continue;
            }
            let indent = line.len() - body.len();
            if indent == 0 {
                frame_at = None;
                open = id_ok(body);
                if !open {
                    errs.push(self.problem(at, format!("`{body}` is not a name: small letters, digits and `_`, with at most one dot")));
                    continue;
                }
                self.concepts.push(Concept {
                    id: body.to_string(),
                    pack: pack.to_string(),
                    parent: None,
                    reality: None,
                    was: vec![],
                    has: vec![],
                    links: vec![],
                    numbers: vec![],
                    frame: None,
                    roles: vec![],
                    at,
                });
                continue;
            }
            if !open {
                if self.concepts.is_empty() {
                    errs.push(self.problem(at, "an indented line before any entry; an entry starts with its name at the left edge".into()));
                }
                continue;
            }
            let Some((key, value)) = body.split_once(':') else {
                errs.push(self.problem(at, format!("`{body}` has no colon; a line is written `key: value`")));
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if frame_at.is_some_and(|f| indent > f) {
                let c = self.concepts.last_mut().expect("an entry is open");
                let wrong = if value.is_empty() || value.contains(' ') || value.contains(',') {
                    Some(format!("the role `{key}` takes one concept"))
                } else if c.roles.iter().any(|r| r.0 == key) {
                    Some(format!("the role `{key}` is filled twice"))
                } else {
                    c.roles.push((key.to_string(), value.to_string(), at));
                    None
                };
                if let Some(text) = wrong {
                    errs.push(self.problem(at, text));
                }
                continue;
            }
            frame_at = None;
            if value.is_empty() {
                errs.push(self.problem(at, format!("`{key}:` says nothing")));
                continue;
            }
            let mut bad: Vec<String> = vec![];
            let c = self.concepts.last_mut().expect("an entry is open");
            match key {
                "is" => {
                    if c.parent.is_some() {
                        bad.push(format!("`{}` has two `is:` lines; a concept belongs to one kind", c.id));
                    } else {
                        c.parent = Some((value.to_string(), at));
                    }
                }
                "reality" => c.reality = Some((value.to_string(), at)),
                "was" => {
                    for name in value.split(',').map(str::trim) {
                        if id_ok(name) {
                            c.was.push((name.to_string(), at));
                        } else {
                            bad.push(format!("`{name}` is not a name a concept could have had"));
                        }
                    }
                }
                "frame" => {
                    if c.frame.is_some() {
                        bad.push(format!("`{}` names two frames", c.id));
                    } else {
                        c.frame = Some((value.to_string(), at));
                        frame_at = Some(indent);
                    }
                }
                _ if amount(value).is_some() => {
                    if c.numbers.iter().any(|x| x.0 == key) {
                        bad.push(format!("`{key}:` is written twice for `{}`", c.id));
                    }
                    c.numbers.push((key.to_string(), amount(value).unwrap_or(0), at));
                }
                _ => {
                    for part in value.split(',') {
                        let p: Vec<&str> = part.split_whitespace().collect();
                        let weight = match p.as_slice() {
                            [_] => Some(100),
                            [_, w] => w.parse::<u8>().ok().filter(|w| *w <= 100),
                            _ => None,
                        };
                        match weight {
                            None if p.is_empty() => bad.push(format!("an empty item in `{key}:`; is there a comma too many?")),
                            None => bad.push(format!("`{}` is not a name with a weight of 0 to 100", part.trim())),
                            Some(w) if key == "has" => c.has.push((p[0].to_string(), w, at)),
                            Some(w) => c.links.push(Link { rel: key.to_string(), to: p[0].to_string(), weight: w, at }),
                        }
                    }
                }
            }
            for text in bad {
                errs.push(self.problem(at, text));
            }
        }
    }

    fn frames_of(&mut self, file: u16, text: &str, errs: &mut Vec<Problem>) {
        let mut open = false;
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            let rest = rest.trim();
            match word {
                "frame_group" => {
                    let p: Vec<&str> = rest.split_whitespace().collect();
                    match p.as_slice() {
                        [group, frame] => self.groups.push((group.to_string(), frame.to_string(), at)),
                        _ => errs.push(self.problem(at, "a group's frame is written `frame_group craft_act make`".into())),
                    }
                }
                "frame" => {
                    let parts = rest.split_once(' ').and_then(|(name, verbs)| verbs.split_once(" | ").map(|(v, p)| (name, v, p)));
                    open = parts.is_some();
                    match parts {
                        Some((name, verb, past)) => self.frames.push(Frame {
                            name: name.to_string(),
                            verb: verb.trim().to_string(),
                            past: past.trim().to_string(),
                            roles: vec![],
                            contract: Contract::default(),
                            condition_lines: vec![],
                            effect_lines: vec![],
                            at,
                        }),
                        None => errs.push(self.problem(at, "a frame is written `frame make make | made`: its name, its verb, the verb's past".into())),
                    }
                }
                "role" | "view" | "requires" | "predicts" if !open => {
                    if self.frames.is_empty() {
                        errs.push(self.problem(at, format!("`{word}` before any frame")));
                    }
                }
                "role" => {
                    let p: Vec<&str> = rest.split_whitespace().collect();
                    if p.len() < 2 || p.len() > 3 {
                        errs.push(self.problem(at, "a role is written `role agent person does:bakes|makes:*`: its name, a kind, and what a candidate must have".into()));
                        continue;
                    }
                    let need = p.get(2).map(|s| s.split('|').map(String::from).collect()).unwrap_or_default();
                    self.frames.last_mut().expect("a frame is open").roles.push(Role { name: p[0].to_string(), ty: p[1].split('|').map(String::from).collect(), need });
                }
                "view" | "requires" | "predicts" => {
                    let frame = self.frames.last_mut().expect("a frame is open");
                    let words: Vec<_> = rest.split_whitespace().collect();
                    let role = |name: &str| frame.roles.iter().position(|r| r.name == name);
                    let accepted = match (word, words.as_slice()) {
                        ("view", [activity, actor]) => role(actor).filter(|_| !frame.contract.views.iter().any(|(a, _, _)| a == activity))
                            .map(|r| frame.contract.views.push((activity.to_string(), r, at))),
                        ("requires", ["owns", actor, object]) => role(actor).zip(role(object))
                            .filter(|(a, b)| a != b).map(|(actor, object)| frame.contract.requires.push(Condition::Owns { actor, object })),
                        ("requires", ["consents", actor]) => role(actor).map(|actor| frame.contract.requires.push(Condition::Consents { actor })),
                        ("predicts", ["transfer", object, from, to]) => role(object).zip(role(from)).zip(role(to))
                            .filter(|((o, f), t)| o != f && o != t && f != t)
                            .map(|((object, from), to)| frame.contract.effects.push(Outcome::Transfer(Transfer { object, from, to }))),
                        ("requires", [name, target]) => Prerequisite::parse(name).zip(role(target))
                            .map(|(test, role)| frame.contract.requires.push(Condition::State { role, test })),
                        ("predicts", [name, target]) => Change::parse(name).zip(role(target))
                            .map(|(change, role)| frame.contract.effects.push(Outcome::State { role, change })),
                        ("predicts", ["clears", name, a, b]) => RoleRelation::parse(name).zip(role(a)).zip(role(b))
                            .filter(|((_, a), b)| a != b)
                            .map(|((relation, subject), object)| frame.contract.effects.push(Outcome::Clears { subject, object, relation })),
                        ("predicts", [name, a, b]) => RoleRelation::parse(name).zip(role(a)).zip(role(b))
                            .filter(|((_, a), b)| a != b)
                            .map(|((relation, subject), object)| frame.contract.effects.push(Outcome::Relation { subject, object, relation })),
                        _ => None,
                    };
                    if accepted.is_some() && word == "requires" { frame.condition_lines.push(at); }
                    if accepted.is_some() && word == "predicts" { frame.effect_lines.push(at); }
                    if accepted.is_none() {
                        errs.push(self.problem(at, format!("invalid frame rule `{word} {rest}`; use a registered predicate with previously declared roles and unique activity views")));
                    }
                }
                _ => errs.push(self.problem(at, format!("`{word}` is not one of: frame, role, view, requires, predicts, frame_group"))),
            }
        }
    }

    fn words_of(&mut self, file: u16, lang: &str, text: &str, errs: &mut Vec<Problem>) {
        const SHAPE: &str = "a word is written `n wolf (wolves) = wolf`: part of speech, the word, its other forms, marks in [ ], `=`, the concept";
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((left, concept)) = line.rsplit_once('=') else {
                errs.push(self.problem(at, SHAPE.into()));
                continue;
            };
            let (pos, rest) = left.trim().split_once(' ').unwrap_or((left.trim(), ""));
            self.spoiled.push((lang.to_string(), concept.trim().to_string()));
            let Some(pos) = Pos::parse(pos) else {
                errs.push(self.problem(at, format!("`{pos}` is not a part of speech; use n, v, adj, adv or phr")));
                continue;
            };
            let mut rest = rest.trim();
            let mut marks: Vec<String> = vec![];
            let mut forms: Vec<String> = vec![];
            let mut ok = true;
            if let Some(i) = rest.find('[') {
                match rest[i..].strip_suffix(']') {
                    Some(inner) => marks = inner[1..].split(',').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect(),
                    None => ok = false,
                }
                rest = rest[..i].trim();
            }
            if let Some(i) = rest.find('(') {
                match rest[i..].strip_suffix(')') {
                    Some(inner) => forms = inner[1..].split(',').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect(),
                    None => ok = false,
                }
                rest = rest[..i].trim();
            }
            let lemma_ok = !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphabetic() || c == ' ' || c == '-' || c == '\'');
            if !ok || !lemma_ok || concept.trim().is_empty() {
                errs.push(self.problem(at, SHAPE.into()));
                continue;
            }
            self.spoiled.pop();
            self.words.push(Word { lang: lang.to_string(), pos, lemma: rest.to_string(), forms, marks, concept: concept.trim().to_string(), at });
        }
    }

    /// The lines `concept = text` of a file of meanings or of hints.
    fn told_of(&self, file: u16, lang: &str, text: &str, how: &str, errs: &mut Vec<Problem>) -> Vec<Meaning> {
        let mut told = vec![];
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line.split_once('=').map(|(a, b)| (a.trim(), b.trim())) {
                Some((c, t)) if !c.is_empty() && !t.is_empty() => {
                    told.push(Meaning { lang: lang.to_string(), concept: c.to_string(), text: t.to_string(), at });
                }
                _ => errs.push(self.problem(at, how.into())),
            }
        }
        told
    }

    fn game_of(&mut self, file: u16, text: &str, errs: &mut Vec<Problem>) {
        for (n, raw) in text.lines().enumerate() {
            let at = At { file, line: n as u32 + 1 };
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (list, rest) = line.split_once(' ').unwrap_or((line, ""));
            if list == "in_code" {
                let mut w = rest.split_whitespace();
                let list = w.next().unwrap_or_default().to_string();
                self.game.extend(w.map(|name| GameName { list: list.clone(), name: name.to_string(), target: None, at }));
                continue;
            }
            match rest.split_once('=').map(|(a, b)| (a.trim(), b.trim())) {
                Some((name, to)) if !name.is_empty() && !to.is_empty() && !name.contains(' ') && !to.contains(' ') => {
                    self.game.push(GameName { list: list.to_string(), name: name.to_string(), target: Some(to.to_string()), at });
                }
                _ => errs.push(self.problem(at, "a name of the game is written `item Knife = knife`, `legend Big = size:big` or `in_code legend Be Have`".into())),
            }
        }
    }

    /// The position of each concept by its name.
    pub fn index(&self) -> BTreeMap<&str, usize> {
        let mut m = BTreeMap::new();
        for (i, c) in self.concepts.iter().enumerate() {
            m.entry(c.id.as_str()).or_insert(i);
        }
        m
    }

    /// Whether a concept is the named kind or belongs to it, however far up.
    pub fn under(&self, index: &BTreeMap<&str, usize>, id: &str, kind: &str) -> bool {
        let mut cur = Some(id);
        for _ in 0..=self.concepts.len() {
            let Some(c) = cur else { return false };
            if c == kind {
                return true;
            }
            cur = index.get(c).and_then(|&i| self.concepts[i].parent.as_ref()).map(|p| p.0.as_str());
        }
        false
    }

    pub fn dim(&self, name: &str) -> Option<&Dim> {
        self.dims.iter().find(|d| d.name == name)
    }

    pub fn relation(&self, name: &str) -> Option<&Relation> {
        self.relations.iter().find(|r| r.name == name)
    }

    /// The one who does an activity: the first of the doer's roles its entry fills.
    pub fn doer_of<'a>(&self, c: &'a Concept) -> Option<&'a str> {
        self.doer.iter().find_map(|d| c.roles.iter().find(|r| &r.0 == d)).map(|r| r.1.as_str())
    }

    /// What the activities say of the concepts in their roles, in the order of the activities.
    pub fn given(&self) -> Vec<Given<'_>> {
        let index = self.index();
        let mut out: Vec<Given<'_>> = vec![];
        for c in self.concepts.iter().filter(|c| c.frame.is_some()) {
            let filler = |role: &str| match role {
                "activity" => Some(c.id.as_str()),
                "doer" => self.doer_of(c),
                _ => c.roles.iter().find(|r| r.0 == role).map(|r| r.1.as_str()),
            };
            for g in &self.gives {
                let (Some(who), Some(to)) = (filler(&g.who), filler(&g.what)) else { continue };
                if let Some((activity, subject)) = &g.when {
                    if !self.under(&index, &c.id, activity) || !self.under(&index, who, subject) { continue; }
                }
                // two activities may say the same of one person: the smith forges and smelts at the smithy
                if !out.iter().any(|o| (o.who, o.rel, o.to) == (who, g.rel.as_str(), to)) {
                    out.push(Given { who, rel: &g.rel, to, weight: g.weight, act: &c.id });
                }
            }
        }
        out
    }

    /// The concept a feature's value names, if it names one: `pots` and `pot` are both the pot,
    /// `baking` is the activity `bake`.
    fn named<'a>(&'a self, index: &BTreeMap<&'a str, usize>, short: &BTreeMap<&'a str, &'a str>, v: &str) -> Option<&'a str> {
        let hit = |v: &str| index.get_key_value(v).map(|x| *x.0).or_else(|| short.get(v).copied());
        let verb = |v: &str| {
            let said = |w: &&Word| w.pos == Pos::Verb && !w.lemma.contains(' ') && (crate::forms::ing(&w.lemma, w.marks.iter().any(|m| m == "double")) == v);
            self.words.iter().find(said).map(|w| w.concept.as_str())
        };
        hit(v).or_else(|| v.strip_suffix('s').and_then(hit)).or_else(|| verb(v))
    }

    pub fn frame(&self, name: &str) -> Option<&Frame> {
        self.frames.iter().find(|f| f.name == name)
    }

    /// The values of the four shapes of `game.txt`: `workplace` (a place kind, and pairs of trades
    /// `first/later`), `home` (1, 2, 3 ... in order, each a trade), `recipe` (an activity, and the
    /// items and options of `recipe_wrong`) and `cook` (1, 2, 3 ... in order, each a recipe).
    fn check_shapes(&self, index: &BTreeMap<&str, usize>, errs: &mut Vec<Problem>) {
        let places = names_in(&self.game, "place");
        let trades = names_in(&self.game, "trade");
        let recipes = names_in(&self.game, "recipe");
        let concepts: Vec<&str> = self.concepts.iter().map(|c| c.id.as_str()).collect();
        let kinds: Vec<String> = self.game.iter().filter(|g| g.list == "thing").map(|g| g.name.to_lowercase()).collect();
        let kind_names: Vec<&str> = kinds.iter().map(String::as_str).collect();
        let (mut homes, mut cooks) = (0usize, 0usize);
        for g in self.game.iter().filter(|g| SHAPED_LISTS.contains(&g.list.as_str())) {
            let Some(to) = g.target.as_deref() else {
                errs.push(self.problem(g.at, format!("`{} {}` needs a value: `{} {} = ...`", g.list, g.name, g.list, g.name)));
                continue;
            };
            match g.list.as_str() {
                "workplace" => {
                    if !places.contains(&g.name.as_str()) {
                        errs.push(self.problem(g.at, not_known("place kind", &g.name, &places)));
                    }
                    for pair in to.split(',') {
                        match pair.split_once('/') {
                            Some((first, later)) if !first.is_empty() && !later.is_empty() && !later.contains('/') => {
                                for t in [first, later] {
                                    if !trades.contains(&t) {
                                        errs.push(self.problem(g.at, not_known("trade", t, &trades)));
                                    }
                                }
                            }
                            _ => errs.push(self.problem(g.at, "a workplace is written `workplace Square = stallkeeper/stallkeeper`: the trade of the first shift and the trade of the later one, joined by `/`; more pairs follow after `,`".into())),
                        }
                    }
                }
                "home" => {
                    homes += 1;
                    if g.name != homes.to_string() {
                        errs.push(self.problem(g.at, format!("the homes are numbered 1, 2, 3 in the order they are written: this is `{}` and should be {homes}", g.name)));
                    }
                    if !trades.contains(&to) {
                        errs.push(self.problem(g.at, not_known("trade", to, &trades)));
                    }
                }
                "recipe" => {
                    if !index.contains_key(g.name.as_str()) {
                        errs.push(self.problem(g.at, not_known("activity", &g.name, &concepts)));
                    } else if !self.under(index, &g.name, "activity") {
                        errs.push(self.problem(g.at, format!("`{}` is no activity, and a recipe is written on one", g.name)));
                    }
                    if let Some(why) = recipe_wrong(to, &kind_names) {
                        errs.push(self.problem(g.at, why));
                    }
                }
                "cook" => {
                    cooks += 1;
                    if g.name != cooks.to_string() {
                        errs.push(self.problem(g.at, format!("the cooks are numbered 1, 2, 3 in the order they try recipes: this is `{}` and should be {cooks}", g.name)));
                    }
                    if !recipes.contains(&to) {
                        errs.push(self.problem(g.at, format!("`{to}` has no `recipe` line, so a cook cannot make it")));
                    }
                }
                _ => {}
            }
        }
    }

    fn check(&self, errs: &mut Vec<Problem>) {
        let index = self.index();
        let names: Vec<&str> = self.concepts.iter().map(|c| c.id.as_str()).collect();
        // a near name is offered; failing one, where the known names are listed
        let unknown_or = |what: &str, name: &str, known: &[&str], hint: &str| match nearest(name, known) {
            Some(n) => format!("there is no {what} `{name}`; did you mean `{n}`?"),
            None if hint.is_empty() => format!("there is no {what} `{name}`"),
            None => format!("there is no {what} `{name}`; {hint}"),
        };
        let unknown = |what: &str, name: &str, known: &[&str]| unknown_or(what, name, known, "");

        // the schema
        for (i, d) in self.dims.iter().enumerate() {
            if self.dims[..i].iter().any(|o| o.name == d.name) {
                errs.push(self.problem(d.at, format!("`{}` is declared twice", d.name)));
            }
            if DERIVED.contains(&d.name.as_str()) {
                errs.push(self.problem(d.at, format!("`{}` is made from the roles of an activity and cannot be declared", d.name)));
            }
        }
        for (i, r) in self.relations.iter().enumerate() {
            if self.relations[..i].iter().any(|o| o.name == r.name) {
                errs.push(self.problem(r.at, format!("the relation `{}` is declared twice", r.name)));
            }
            if LINES.contains(&r.name.as_str()) {
                errs.push(self.problem(r.at, format!("`{}` is a line of every entry and cannot name a relation", r.name)));
            }
            if DERIVED.contains(&r.dim.as_str()) || self.dim(&r.dim).is_some_and(|d| d.kind != DimKind::Feature) {
                errs.push(self.problem(r.at, format!("`{}` cannot describe a concept as `{}`: that is no feature", r.name, r.dim)));
            }
            for k in r.from.iter().chain(&r.to) {
                if !index.contains_key(k.as_str()) {
                    errs.push(self.problem(r.at, unknown("concept", k, &names)));
                }
            }
        }

        // the numbers made from the names, which saved games hold
        let mut keys: BTreeMap<u32, &str> = BTreeMap::new();
        for c in &self.concepts {
            for (name, at, earlier) in std::iter::once((&c.id, c.at, false)).chain(c.was.iter().map(|w| (&w.0, w.1, true))) {
                if earlier && index.contains_key(name.as_str()) {
                    errs.push(self.problem(at, format!("`{name}` is the name of a concept now, so it cannot be an earlier name of `{}`", c.id)));
                } else if let Some(o) = keys.insert(key(name), name) {
                    if o != name {
                        errs.push(self.problem(at, format!("`{name}` and `{o}` happen to get the same number; give one of them another name")));
                    } else if name != &c.id {
                        errs.push(self.problem(at, format!("`{name}` is given twice as an earlier name")));
                    }
                }
            }
        }

        // the numbers, and what is said of them
        let number_names: Vec<&str> = self.numbers.iter().map(|n| n.name.as_str()).collect();
        for (i, n) in self.numbers.iter().enumerate() {
            if self.numbers[..i].iter().any(|o| o.name == n.name) {
                errs.push(self.problem(n.at, format!("the number `{}` is declared twice", n.name)));
            }
            if LINES.contains(&n.name.as_str()) || self.relation(&n.name).is_some() {
                errs.push(self.problem(n.at, format!("`{}` is another line of an entry and cannot name a number", n.name)));
            }
            for k in n.of.iter().filter(|k| !index.contains_key(k.as_str())) {
                errs.push(self.problem(n.at, unknown("concept", k, &names)));
            }
        }
        for b in &self.bands {
            if !self.numbers.iter().any(|n| n.name == b.number && !n.yesno) {
                errs.push(self.problem(b.at, unknown("number", &b.number, &number_names)));
            }
            let values: &[String] = self.dim(&b.dim).map(|d| d.values.as_slice()).unwrap_or(&[]);
            if values.is_empty() {
                errs.push(self.problem(b.at, format!("`{}` is no scale and no choice, so no number can give it", b.dim)));
                continue;
            }
            for (i, s) in b.steps.iter().enumerate() {
                if !values.contains(&s.value) {
                    errs.push(self.problem(b.at, format!("`{}` is not a value of `{}`; they are: {}", s.value, b.dim, values.join(", "))));
                }
                if s.from > s.to || b.steps[..i].iter().any(|o| o.from <= s.to && s.from <= o.to) {
                    errs.push(self.problem(b.at, format!("the numbers of `{}` run backwards or into another step's", s.value)));
                }
            }
        }

        for g in &self.gives {
            if let Some((activity, subject)) = &g.when {
                for kind in [activity, subject] {
                    if !index.contains_key(kind.as_str()) {
                        errs.push(self.problem(g.at, format!("unknown concept in gives condition: `{kind}`")));
                    }
                }
            }
            if self.relation(&g.rel).is_none() {
                errs.push(self.problem(g.at, unknown("relation", &g.rel, &self.relations.iter().map(|r| r.name.as_str()).collect::<Vec<_>>())));
            }
        }

        // the tree
        let tree_from = errs.len();
        let mut looped: Vec<&str> = vec![];
        let mut roots = 0;
        for (i, c) in self.concepts.iter().enumerate() {
            if index[c.id.as_str()] != i {
                let first = self.concepts[index[c.id.as_str()]].at;
                errs.push(self.problem(c.at, format!("`{}` is written twice; the first is at {}:{}", c.id, self.files[first.file as usize], first.line)));
            }
            match &c.parent {
                None => {
                    roots += 1;
                    if roots > 1 {
                        errs.push(self.problem(c.at, format!("`{}` has no `is:` line; only the top of the tree has none", c.id)));
                    }
                }
                Some((p, at)) if !index.contains_key(p.as_str()) => errs.push(self.problem(*at, unknown("concept", p, &names))),
                Some((_, at)) => {
                    // a loop is reported once, at the first of its members
                    let mut chain: Vec<&str> = vec![];
                    let mut cur = c.parent.as_ref().map(|p| p.0.as_str());
                    while let Some(p) = cur {
                        if looped.contains(&p) || chain.len() > self.concepts.len() {
                            break;
                        }
                        chain.push(p);
                        if p == c.id {
                            let through: Vec<&str> = chain.iter().copied().filter(|x| *x != c.id).collect();
                            let via = if through.is_empty() { String::new() } else { format!(", through {}", through.join(", ")) };
                            errs.push(self.problem(*at, format!("`{}` is a kind of itself{via}", c.id)));
                            looped.extend(chain.iter().copied());
                            break;
                        }
                        cur = index.get(p).and_then(|&j| self.concepts[j].parent.as_ref()).map(|p| p.0.as_str());
                    }
                }
            }
            if let Some((r, at)) = &c.reality {
                if !REALITIES.contains(&r.as_str()) {
                    errs.push(self.problem(*at, format!("`{r}` is not one of: {}", REALITIES.join(", "))));
                }
            }
        }

        // with the tree wrong, a concept's kind is unknown and every check below would say so again
        if errs.len() > tree_from {
            return;
        }

        // what each entry says
        let dim_names: Vec<&str> = self.dims.iter().map(|d| d.name.as_str()).collect();
        let rel_names: Vec<&str> = self.relations.iter().map(|r| r.name.as_str()).collect();
        let frame_names: Vec<&str> = self.frames.iter().map(|f| f.name.as_str()).collect();
        let mut short: BTreeMap<&str, &str> = BTreeMap::new();
        for n in &names {
            short.entry(n.rsplit('.').next().unwrap_or(n)).or_insert(n);
        }
        let given = self.given();
        for c in &self.concepts {
            for (i, (key, _, at)) in c.has.iter().enumerate() {
                if c.has[..i].iter().any(|h| &h.0 == key) {
                    errs.push(self.problem(*at, format!("`{key}` is written twice for `{}`", c.id)));
                }
                let (name, value) = key.split_once(':').map(|(a, b)| (a, Some(b))).unwrap_or((key, None));
                // a value that names a concept is a link, and is written as one
                if let Some(v) = value.and_then(|v| self.named(&index, &short, v)) {
                    let fits = |r: &&Relation| r.dim == name && r.from.iter().any(|k| self.under(&index, &c.id, k)) && r.to.iter().any(|k| self.under(&index, v, k));
                    if let Some(r) = self.relations.iter().find(fits) {
                        errs.push(self.problem(*at, format!("`{v}` is a concept; write `{key}` as the link `{}: {v}`", r.name)));
                        continue;
                    }
                }
                if let Some(b) = self.bands.iter().find(|b| b.dim == name) {
                    errs.push(self.problem(*at, format!("`{name}` is read from a number; write `{}: ...`", b.number)));
                    continue;
                }
                let Some(d) = self.dim(name) else {
                    if let Some(r) = self.relations.iter().find(|r| r.dim == name) {
                        errs.push(self.problem(*at, format!("`{name}` joins two concepts; write it as the link `{}: ...`", r.name)));
                        continue;
                    }
                    errs.push(self.problem(*at, unknown_or("dimension", name, &dim_names, "world/schema.txt lists them")));
                    continue;
                };
                match (d.kind, value) {
                    (DimKind::Flag, Some(_)) => errs.push(self.problem(*at, format!("`{name}` is a mark and takes no value"))),
                    (DimKind::Flag, None) => {}
                    (_, None) => errs.push(self.problem(*at, format!("`{name}` wants a value: `{name}:...`"))),
                    (DimKind::Feature, Some(v)) => {
                        if v.is_empty() {
                            errs.push(self.problem(*at, format!("`{name}:` has no value")));
                        }
                    }
                    (_, Some(v)) => {
                        if !d.values.iter().any(|x| x == v) {
                            errs.push(self.problem(*at, format!("`{v}` is not a value of `{name}`; they are: {}", d.values.join(", "))));
                        }
                    }
                }
            }
            for (name, n, at) in &c.numbers {
                match self.numbers.iter().find(|d| &d.name == name) {
                    None if self.relation(name).is_some() || LINES.contains(&name.as_str()) => errs.push(self.problem(*at, format!("`{name}:` takes no number"))),
                    None => errs.push(self.problem(*at, unknown_or("number", name, &number_names, "world/schema.txt lists them"))),
                    Some(d) => {
                        if d.yesno && *n > 1 {
                            errs.push(self.problem(*at, format!("`{name}:` is yes or no")));
                        }
                        if !d.of.iter().any(|k| self.under(&index, &c.id, k)) {
                            errs.push(self.problem(*at, format!("`{name}` is for: {}; `{}` is none of them", d.of.join(", "), c.id)));
                        }
                    }
                }
            }
            for (i, l) in c.links.iter().enumerate() {
                if number_names.contains(&l.rel.as_str()) {
                    errs.push(self.problem(l.at, format!("`{}:` takes one whole number, or yes or no", l.rel)));
                    continue;
                }
                if c.links[..i].iter().any(|o| o.rel == l.rel && o.to == l.to) {
                    errs.push(self.problem(l.at, format!("`{}: {}` is written twice for `{}`", l.rel, l.to, c.id)));
                }
                if let Some(g) = given.iter().find(|g| g.who == c.id && g.rel == l.rel && g.to == l.to) {
                    errs.push(self.problem(l.at, format!("`{}: {}` is already said by the activity `{}`, where `{}` has a role; take it out here", l.rel, l.to, g.act, c.id)));
                }
                let Some(r) = self.relations.iter().find(|r| r.name == l.rel) else {
                    let mut all = rel_names.clone();
                    all.extend(LINES);
                    errs.push(self.problem(l.at, unknown_or("line or relation", &l.rel, &all, "world/schema.txt lists the relations")));
                    continue;
                };
                if !index.contains_key(l.to.as_str()) {
                    errs.push(self.problem(l.at, unknown("concept", &l.to, &names)));
                    continue;
                }
                if !r.from.iter().any(|k| self.under(&index, &c.id, k)) {
                    errs.push(self.problem(l.at, format!("`{}` starts from: {}; `{}` is none of them", l.rel, r.from.join(", "), c.id)));
                }
                if !r.to.iter().any(|k| self.under(&index, &l.to, k)) {
                    errs.push(self.problem(l.at, format!("`{}` points to: {}; `{}` is none of them", l.rel, r.to.join(", "), l.to)));
                }
            }
            if let Some((f, at)) = &c.frame {
                if !self.under(&index, &c.id, "activity") {
                    errs.push(self.problem(*at, format!("`{}` is not an activity, so it follows no frame", c.id)));
                }
                match self.frame(f) {
                    None => errs.push(self.problem(*at, unknown("frame", f, &frame_names))),
                    Some(fr) => {
                        let roles: Vec<&str> = fr.roles.iter().map(|r| r.name.as_str()).collect();
                        for (role, filler, at) in &c.roles {
                            if !roles.contains(&role.as_str()) {
                                errs.push(self.problem(*at, format!("the frame `{f}` has no role `{role}`; its roles are: {}", roles.join(", "))));
                            }
                            if !index.contains_key(filler.as_str()) {
                                errs.push(self.problem(*at, unknown("concept", filler, &names)));
                            } else if let Some(r) = fr.roles.iter().find(|r| &r.name == role) {
                                if !r.ty.iter().any(|t| self.under(&index, filler, t)) {
                                    errs.push(self.problem(*at, format!("the frame `{f}` wants for `{role}`: {}; `{filler}` is none of them", r.ty.join(", "))));
                                }
                            }
                        }
                    }
                }
            }
        }

        // the frames
        for (i, f) in self.frames.iter().enumerate() {
            if self.frames[..i].iter().any(|o| o.name == f.name) {
                errs.push(self.problem(f.at, format!("the frame `{}` is written twice", f.name)));
            }
            let mut check_role = |role: usize, domain: &str, at: At| {
                let r = &f.roles[role];
                if !r.ty.iter().all(|ty| domain.split('|').any(|kind| self.under(&index, ty, kind))) {
                    errs.push(self.problem(at, format!("frame `{}`: role `{}` must accept only descendants of `{domain}`", f.name, r.name)));
                }
            };
            for (_, role, at) in &f.contract.views { check_role(*role, "being", *at); }
            for (c, &at) in f.contract.requires.iter().zip(&f.condition_lines) {
                match *c {
                    Condition::Owns { actor, object } => { check_role(actor, "being", at); check_role(object, "object", at); }
                    Condition::Consents { actor } => check_role(actor, "being", at),
                    Condition::State { role, test } => {
                        use Prerequisite::*;
                        check_role(role, match test {
                            Broken | Unguarded => "object",
                            InSeason => "crop",
                            Accessible => "place",
                            Alive | Unwounded | SickOrWounded | Dead => "being",
                            Single => "person",
                        }, at);
                    }
                }
            }
            for (effect, &at) in f.contract.effects.iter().zip(&f.effect_lines) {
                match effect {
                    Outcome::Transfer(t) => {
                        check_role(t.from, "being", at);
                        check_role(t.to, "being", at);
                        check_role(t.object, "object", at);
                    }
                    Outcome::Relation { subject, object, relation } | Outcome::Clears { subject, object, relation } => {
                        use RoleRelation::*;
                        let (left, right) = match relation {
                            At => ("being|object", "place"),
                            MarriedTo => ("person", "person"),
                            WoundedEither => ("being", "being"),
                            Knows | MayBelieve => ("being", "idea|event"),
                            Owes => ("being", "being|activity|object"),
                        };
                        check_role(*subject, left, at);
                        check_role(*object, right, at);
                    }
                    Outcome::State { role, change } => {
                        use Change::*;
                        check_role(*role, match change {
                            Created => "object|place",
                            Consumed | Repaired | Gathered | MeatAndTrophy => "object",
                            Built | Safe | GraveDug | WelcomesGuests => "place",
                            GrownOrGathered => "crop",
                            Caught => "fish|fish_food",
                            Cut => "wood",
                            Mined => "material",
                            Readable => "writing",
                            FedAndKept | Dead | Healthy | Calm | Sated | Rested | Suspected
                            | Happy | RemembersWrong | Grateful => "being",
                        }, at);
                    }
                }
            }
            for (i, effect) in f.contract.effects.iter().enumerate() {
                let Outcome::Transfer(t) = effect else { continue };
                if f.contract.effects[..i].iter().any(|e| matches!(e, Outcome::Transfer(other) if other.object == t.object)) {
                    errs.push(self.problem(f.effect_lines[i], format!("frame {} transfers the same object role twice", f.name)));
                }
            }
            for (activity, _, at) in &f.contract.views {
                if !self.under(&index, activity, "activity") {
                    errs.push(self.problem(*at, format!("frame `{}`: view `{activity}` must name an activity", f.name)));
                }
            }
            for r in &f.roles {
                for ty in r.ty.iter().filter(|t| !index.contains_key(t.as_str())) {
                    errs.push(self.problem(f.at, format!("in the frame `{}`, the role `{}`: {}", f.name, r.name, unknown("concept", ty, &names))));
                }
            }
        }
        for (group, frame, at) in &self.groups {
            if !index.contains_key(group.as_str()) {
                errs.push(self.problem(*at, unknown("concept", group, &names)));
            }
            if self.frame(frame).is_none() {
                errs.push(self.problem(*at, unknown("frame", frame, &frame_names)));
            }
        }

        // the names the game's code has for them
        let mut lists: Vec<&str> = self.lists.iter().map(String::as_str).collect();
        lists.extend(SHAPED_LISTS.iter().copied());
        let mut called: BTreeMap<(&str, &str), At> = BTreeMap::new();
        for g in &self.game {
            if !lists.contains(&g.list.as_str()) {
                errs.push(self.problem(g.at, unknown_or("list", &g.list, &lists, &format!("they are: {}", lists.join(", ")))));
            }
            if let Some(first) = called.insert((g.list.as_str(), g.name.as_str()), g.at) {
                errs.push(self.problem(g.at, format!("`{} {}` is written twice; the first is on line {}", g.list, g.name, first.line)));
            }
            if SHAPED_LISTS.contains(&g.list.as_str()) {
                continue;
            }
            let Some(to) = &g.target else { continue };
            match to.split_once(':') {
                None if !index.contains_key(to.as_str()) => errs.push(self.problem(g.at, unknown("concept", to, &names))),
                None => {}
                Some((d, v)) => match self.dim(d) {
                    None => errs.push(self.problem(g.at, unknown_or("dimension", d, &dim_names, "world/schema.txt lists them"))),
                    Some(dim) if dim.kind == DimKind::Flag || v.is_empty() => errs.push(self.problem(g.at, format!("`{to}` is no feature with a value"))),
                    Some(dim) if !dim.values.is_empty() && !dim.values.iter().any(|x| x == v) => {
                        errs.push(self.problem(g.at, format!("`{v}` is not a value of `{d}`; they are: {}", dim.values.join(", "))));
                    }
                    Some(_) => {}
                },
            }
        }
        self.check_shapes(&index, errs);

        // the words
        let mut inner = vec![false; self.concepts.len()];
        for c in &self.concepts {
            if let Some(&p) = c.parent.as_ref().and_then(|p| index.get(p.0.as_str())) {
                inner[p] = true;
            }
        }
        let mut langs: Vec<&str> = vec![];
        let mut seen: BTreeMap<(&str, Pos, &str, &str), At> = BTreeMap::new();
        // per language: which concepts have a word, and which a verb
        let mut named: BTreeMap<(&str, usize), bool> = BTreeMap::new();
        for w in &self.words {
            if !langs.contains(&w.lang.as_str()) {
                langs.push(w.lang.as_str());
            }
            let Some(&ci) = index.get(w.concept.as_str()) else {
                errs.push(self.problem(w.at, unknown("concept", &w.concept, &names)));
                continue;
            };
            if let Some(first) = seen.insert((w.lang.as_str(), w.pos, w.lemma.as_str(), w.concept.as_str()), w.at) {
                errs.push(self.problem(w.at, format!("`{}` is written twice for `{}`; the first is on line {}", w.lemma, w.concept, first.line)));
            }
            let is_act = self.under(&index, &w.concept, "activity");
            if w.pos == Pos::Verb && !is_act {
                errs.push(self.problem(w.at, format!("a verb names an activity, and `{}` is not one; write the activity as its own concept and name it here", w.concept)));
            }
            let most = match w.pos {
                Pos::Noun => 1,
                Pos::Verb => 2,
                _ => 0,
            };
            if w.forms.len() > most {
                let hint = match w.pos {
                    Pos::Noun => "a noun takes one: its plural",
                    Pos::Verb => "a verb takes one or two: its past, then its past participle",
                    _ => "this part of speech does not change",
                };
                errs.push(self.problem(w.at, format!("too many forms in ( ) for `{}`; {hint}", w.lemma)));
            }
            for m in &w.marks {
                if !MARKS.contains(&m.as_str()) && !m.starts_with("known ") {
                    errs.push(self.problem(w.at, format!("`{m}` is not a mark; they are: {}, known <where>", MARKS.join(", "))));
                }
            }
            let e = named.entry((w.lang.as_str(), ci)).or_insert(false);
            *e |= w.pos == Pos::Verb;
        }
        let mut told: std::collections::BTreeSet<(bool, &str, &str)> = Default::default();
        for (m, hint) in self.meanings.iter().map(|m| (m, false)).chain(self.hints.iter().map(|m| (m, true))) {
            if !index.contains_key(m.concept.as_str()) {
                errs.push(self.problem(m.at, unknown("concept", &m.concept, &names)));
                continue;
            }
            if !told.insert((hint, &m.lang, &m.concept)) {
                errs.push(self.problem(m.at, if hint { format!("`{}` has two lines of hints; put them on one", m.concept) } else { format!("`{}` has two meanings; a second sense is a concept of its own", m.concept) }));
            }
            let words: Vec<String> = m.text.split(|c: char| !(c.is_alphabetic() || c == '\'')).map(str::to_lowercase).collect();
            for w in self.words.iter().filter(|w| w.lang == m.lang && w.concept == m.concept && !w.lemma.contains(' ')) {
                if words.contains(&w.lemma.to_lowercase()) {
                    errs.push(self.problem(m.at, format!("the {} of `{}` uses its own word, `{}`", if hint { "line of hints" } else { "meaning" }, m.concept, w.lemma)));
                }
            }
        }
        for lang in langs {
            for (i, c) in self.concepts.iter().enumerate() {
                if inner[i] {
                    continue;
                }
                let is_act = self.under(&index, &c.id, "activity");
                match named.get(&(lang, i)) {
                    None if self.spoiled.iter().any(|s| s.0 == lang && s.1 == c.id) => {}
                    None => errs.push(self.problem(c.at, format!("`{}` has no word in `{lang}`; add a line to packs/{}/{lang}/words.txt", c.id, c.pack))),
                    Some(false) if is_act => errs.push(self.problem(c.at, format!("the activity `{}` has no verb in `{lang}`; add a `v` line to packs/{}/{lang}/words.txt", c.id, c.pack))),
                    _ => {}
                }
            }
        }
    }

    /// Two word lines of one language, one part of speech and one lemma (compared in lower case)
    /// that name different concepts: a word names one concept of its kind, unless one of the two
    /// lines is marked `local`. Named at the later line, with the earlier one.
    fn word_clashes(&self) -> Vec<Problem> {
        let mut out = vec![];
        for (j, w) in self.words.iter().enumerate() {
            if w.marks.iter().any(|m| m == "local") {
                continue;
            }
            let lemma = w.lemma.to_lowercase();
            let first = self.words[..j].iter().find(|o| {
                o.lang == w.lang && o.pos == w.pos && o.lemma.to_lowercase() == lemma && o.concept != w.concept && !o.marks.iter().any(|m| m == "local")
            });
            if let Some(o) = first {
                let file = self.files.get(o.at.file as usize).cloned().unwrap_or_default();
                out.push(self.problem(w.at, format!("the word `{}` already names `{}` at {file}:{}; a word names one concept of its kind, or mark one of them `local`", w.lemma, o.concept, o.at.line)));
            }
        }
        out
    }

    /// Things worth a look that stop nothing: a feature the concept's kind has already, and an
    /// activity whose entry fills no role, and a word that names two concepts (`word_clashes`).
    pub fn notes(&self) -> Vec<Problem> {
        let index = self.index();
        let inner: Vec<&str> = self.concepts.iter().filter_map(|c| c.parent.as_ref().map(|p| p.0.as_str())).collect();
        let mut out = self.word_clashes();
        for c in &self.concepts {
            if !c.roles.is_empty() || c.frame.as_ref().is_some_and(|f| f.0 == "none") || !self.under(&index, &c.id, "activity") || inner.contains(&c.id.as_str()) {
            } else {
                out.push(self.problem(c.at, format!("`{}` fills no role of a frame, so nothing can be asked about it", c.id)));
            }
            // the same feature with the same weight as the kind's: it is inherited anyway
            let mut up = c.parent.as_ref().and_then(|p| index.get(p.0.as_str()));
            let mut seen: Vec<&str> = vec![];
            while let Some(&i) = up {
                let p = &self.concepts[i];
                for (k, w, at) in &c.has {
                    if let Some(o) = p.has.iter().find(|h| &h.0 == k) {
                        if !seen.contains(&k.as_str()) {
                            seen.push(k);
                            if o.1 == *w {
                                out.push(self.problem(*at, format!("`{}` has `{k}` from `{}` already, with the same weight", c.id, p.id)));
                            }
                        }
                    }
                }
                up = p.parent.as_ref().and_then(|p| index.get(p.0.as_str()));
            }
        }
        out
    }
}

/// The number a line gives: whole digits, or yes and no.
fn amount(s: &str) -> Option<u32> {
    match s {
        "yes" => Some(1),
        "no" => Some(0),
        _ if s.bytes().all(|b| b.is_ascii_digit()) => s.parse().ok(),
        _ => None,
    }
}

/// `value from coins: cheap 0-1 30, dear 30-99 70, precious 100- 90`
fn band(text: &str, at: At) -> Option<Band> {
    let (head, steps) = text.split_once(':')?;
    let (dim, number) = head.split_once(" from ")?;
    let step = |s: &str| {
        let p: Vec<&str> = s.split_whitespace().collect();
        let [value, range, weight] = p.as_slice() else { return None };
        let (from, to) = range.split_once('-')?;
        Some(Step {
            value: value.to_string(),
            from: from.parse().ok()?,
            to: if to.is_empty() { u32::MAX } else { to.parse().ok()? },
            weight: weight.parse().ok().filter(|w| *w <= 100)?,
        })
    };
    let steps: Option<Vec<Step>> = steps.split(',').map(step).collect();
    Some(Band { dim: dim.trim().to_string(), number: number.trim().to_string(), steps: steps?, at })
}

fn id_ok(s: &str) -> bool {
    !s.is_empty()
        && s.matches('.').count() <= 1
        && !s.starts_with('.')
        && !s.ends_with('.')
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
}

/// The names a list of `game.txt` has, in the order of the file.
fn names_in<'a>(game: &'a [GameName], list: &str) -> Vec<&'a str> {
    game.iter().filter(|g| g.list == list).map(|g| g.name.as_str()).collect()
}

/// The message for a name that is none of `known`: the nearest of them, or else all of them.
fn not_known(what: &str, name: &str, known: &[&str]) -> String {
    match nearest(name, known) {
        Some(n) => format!("there is no {what} `{name}`; did you mean `{n}`?"),
        None => format!("there is no {what} `{name}`; they are: {}", known.join(", ")),
    }
}

/// What is wrong with a recipe's value, or `None` when it is right. The value is
/// `in*n,in*n>out*n[;tool=KIND][;minutes=M][;wear=W][;oven]`: the items in (none is allowed), `>`,
/// the items out (at least one), then options, each at most once. Each kind is one of `kinds`.
fn recipe_wrong(value: &str, kinds: &[&str]) -> Option<String> {
    let mut parts = value.split(';');
    let Some((ins, outs)) = parts.next().unwrap_or("").split_once('>') else {
        return Some("a recipe is written `recipe bake = flour*1,wood*1>loaf*3;minutes=45;oven`: the items in, `>`, the items out, then options".into());
    };
    if outs.is_empty() {
        return Some("a recipe makes something: write the items it makes after `>`".into());
    }
    for item in ins.split(',').filter(|s| !s.is_empty()).chain(outs.split(',')) {
        if let Some(why) = item_wrong(item, kinds) {
            return Some(why);
        }
    }
    let mut seen: Vec<&str> = vec![];
    for opt in parts {
        let (key, val) = match opt.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (opt, None),
        };
        if seen.contains(&key) {
            return Some(format!("`{key}` is written twice in one recipe"));
        }
        seen.push(key);
        let wrong = match (key, val) {
            ("tool", Some(k)) if kinds.contains(&k) => None,
            ("tool", Some(k)) => Some(not_known("item kind", k, kinds)),
            ("minutes", Some(m)) if m.parse::<u16>().is_ok() => None,
            ("wear", Some(w)) if w.parse::<u8>().is_ok() => None,
            ("oven", None) => None,
            _ => Some(format!("`{opt}` is no option of a recipe; they are `tool=KIND`, `minutes=M`, `wear=W` and `oven`")),
        };
        if wrong.is_some() {
            return wrong;
        }
    }
    None
}

/// What is wrong with one item of a recipe, `wood*2`: a kind of `kinds` and a number from 1.
fn item_wrong(item: &str, kinds: &[&str]) -> Option<String> {
    let Some((kind, n)) = item.split_once('*') else {
        return Some(format!("`{item}` is no item of a recipe; write `kind*number`, as `wood*2`"));
    };
    if !n.parse::<u16>().is_ok_and(|n| n > 0) {
        return Some(format!("the number of `{item}` is a whole number from 1"));
    }
    if kinds.contains(&kind) {
        None
    } else {
        Some(not_known("item kind", kind, kinds))
    }
}

/// The known name closest to a mistyped one, if one is close enough to be meant.
pub fn nearest<'a>(name: &str, known: &[&'a str]) -> Option<&'a str> {
    let limit = if name.len() <= 4 { 1 } else { 2 };
    let mut best: Option<(&str, usize)> = None;
    for k in known {
        let d = distance(name, k, limit);
        if d <= limit && best.map_or(true, |b| d < b.1) {
            best = Some((k, d));
        }
    }
    best.map(|b| b.0)
}

/// Edit distance, given up as `limit + 1` once it must exceed the limit.
fn distance(a: &str, b: &str, limit: usize) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > limit {
        return limit + 1;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cur = row[j];
            row[j] = (prev + usize::from(a[i - 1] != b[j - 1])).min(row[j] + 1).min(row[j - 1] + 1);
            prev = cur;
        }
    }
    row[b.len()]
}
