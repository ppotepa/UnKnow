//! One frame as one clause of English, by rules: the verb's forms, the roles
//! in their places, the mode as statement, denial, guess, wish or question,
//! and whatever detail each role still has. Nothing here is a stored sentence.
//!
//! A role that says nothing is left out. An agent that says nothing turns a
//! verb with a direct object into the passive ("someone was attacked"). Verbs
//! of a state (feel, owe, need, seek, offer, be found) are in the present
//! unless the frame names a time.

use crate::{join, num, Cx, MASS};
use crate::face::Reading;
use world::{Feeling, Stance, Who, Facet, Stuff, Moment, Site};

/// How a verb is said: base, third person present, past, past participle,
/// and the word before the patient ("" when the patient is the direct object).
#[derive(Clone, Copy)]
pub(crate) struct Lex {
    pub base: &'static str,
    third: &'static str,
    past: &'static str,
    part: &'static str,
    prep: &'static str,
}

const fn lx(base: &'static str, third: &'static str, past: &'static str, part: &'static str, prep: &'static str) -> Lex {
    Lex { base, third, past, part, prep }
}

/// The plain word of a verb, or the wider one an educated speaker uses.
fn lex(v: &str, wide: bool) -> Lex {
    match (v, wide) {
        ("Attack", false) => lx("attack", "attacks", "attacked", "attacked", ""),
        ("Attack", true) => lx("assault", "assaults", "assaulted", "assaulted", ""),
        ("Flee", _) => lx("flee", "flees", "fled", "fled", "from"),
        ("Kill", false) => lx("kill", "kills", "killed", "killed", ""),
        ("Kill", true) => lx("slay", "slays", "slew", "slain", ""),
        ("Hunt", _) => lx("hunt", "hunts", "hunted", "hunted", ""),
        ("Steal", false) => lx("steal", "steals", "stole", "stolen", "from"),
        ("Steal", true) => lx("take", "takes", "took", "taken", "from"),
        ("Give", false) => lx("give", "gives", "gave", "given", "to"),
        ("Give", true) => lx("present", "presents", "presented", "presented", "to"),
        ("Aid", false) => lx("save", "saves", "saved", "saved", ""),
        ("Aid", true) => lx("rescue", "rescues", "rescued", "rescued", ""),
        ("Insult", false) => lx("insult", "insults", "insulted", "insulted", ""),
        ("Insult", true) => lx("offend", "offends", "offended", "offended", ""),
        ("Lie", false) => lx("lie", "lies", "lied", "lied", "to"),
        ("Lie", true) => lx("deceive", "deceives", "deceived", "deceived", ""),
        ("BreakPromise", false) => lx("break a promise", "breaks a promise", "broke a promise", "broken a promise", "to"),
        ("BreakPromise", true) => lx("break faith", "breaks faith", "broke faith", "broken faith", "with"),
        ("Trespass", _) => lx("trespass", "trespasses", "trespassed", "trespassed", ""),
        ("Quarrel", _) => lx("quarrel", "quarrels", "quarrelled", "quarrelled", "with"),
        ("Frighten", _) => lx("frighten", "frightens", "frightened", "frightened", ""),
        ("Ruin", _) => lx("ruin", "ruins", "ruined", "ruined", ""),
        ("Feel", _) => lx("feel", "feels", "felt", "felt", "about"),
        ("Owe", _) => lx("owe", "owes", "owed", "owed", ""),
        ("Need", _) => lx("need", "needs", "needed", "needed", ""),
        ("Offer", _) => lx("offer", "offers", "offered", "offered", "to"),
        ("Borrow" | "Look" | "Find", _) => lx("seek", "seeks", "sought", "sought", "from"),
        ("Live", _) => lx("be", "is", "was", "been", ""),
        _ => lx("be", "is", "was", "been", ""),
    }
}

/// A feeling toward someone as a verb, plain or wide.
fn feel_lex(f: Feeling, wide: bool) -> Lex {
    match (f, wide) {
        (Feeling::Liking, false) => lx("like", "likes", "liked", "liked", ""),
        (Feeling::Liking, true) => lx("admire", "admires", "admired", "admired", ""),
        (Feeling::Trust, false) => lx("trust", "trusts", "trusted", "trusted", ""),
        (Feeling::Trust, true) => lx("rely", "relies", "relied", "relied", "on"),
        (Feeling::Contempt, false) => lx("despise", "despises", "despised", "despised", ""),
        (Feeling::Contempt, true) => lx("scorn", "scorns", "scorned", "scorned", ""),
        (Feeling::Fear, false) => lx("fear", "fears", "feared", "feared", ""),
        (Feeling::Fear, true) => lx("dread", "dreads", "dreaded", "dreaded", ""),
    }
}

/// True for a verb of a lasting state rather than an event.
fn state(v: &str) -> bool {
    matches!(v, "Feel" | "Owe" | "Need" | "Borrow" | "Look" | "Find" | "Offer" | "Live")
}

const COMPASS: [&str; 8] = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];

/// "a" or "an" before a word.
fn article(w: &str) -> &'static str {
    if w.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// Which roles a clause leaves out.
#[derive(Clone, Copy, Default)]
struct Skip {
    patient: bool,
    thing: bool,
    place: bool,
    time: bool,
}

impl Cx<'_> {
    /// The verb of a frame: a feeling's own verb when the frame holds one.
    fn lexeme(&self, f: &Reading) -> (Lex, bool) {
        let wide = self.lv == 2;
        match (f.verb, f.thing, f.patient) {
            ("Feel", Stuff::Feeling(c), p) if p != Who::Unknown => (feel_lex(Feeling::from_code(c), wide), true),
            _ => (lex(f.verb, wide), false),
        }
    }

    fn me(&self, r: Who) -> bool {
        r == Who::Person(self.sp.id)
    }

    fn you(&self, r: Who) -> bool {
        r == Who::Person(self.li)
    }

    /// A participant as a subject: I, you, a name, "a farmer", "someone", "the boar".
    pub(crate) fn nom(&self, r: Who) -> String {
        match r {
            Who::Person(p) => self.subj(p),
            Who::Kind(k) => {
                let w = self.n.kind(k);
                format!("{} {w}", article(&w))
            }
            Who::Unknown | Who::Someone => "someone".into(),
            Who::SomeBeast => "an animal".into(),
            Who::Unspecified => "something".into(),
            Who::Beast(b) => format!("the {}", self.n.beast(b)),
            Who::Town => "the town".into(),
        }
    }

    /// A participant as an object; reflexive when it is the subject again.
    fn acc(&self, r: Who, subject: Who) -> String {
        match (r, subject) {
            (Who::Person(p), Who::Person(s)) => self.obj(p, s),
            (Who::Person(p), _) => self.obj(p, PersonId(u32::MAX - 2)),
            _ => self.nom(r),
        }
    }

    /// A thing as a noun phrase: "bread", "a knife", "five coins", "the fields".
    fn thing_words(&self, t: Stuff) -> String {
        match t {
            Stuff::None => String::new(),
            Stuff::Item(i) => {
                let w = self.n.item(i);
                if MASS.iter().any(|m| w.ends_with(m)) {
                    w
                } else {
                    format!("{} {w}", article(&w))
                }
            }
            Stuff::Coins(1) => "one coin".into(),
            Stuff::Coins(c) => format!("{} coins", num(u32::from(c))),
            Stuff::Fields => "the fields".into(),
            Stuff::Stores => "the stores".into(),
            Stuff::Help => "help".into(),
            Stuff::Work => "work".into(),
            Stuff::Feeling(c) => Feeling::from_code(c).word().into(),
        }
    }

    /// Where, in words; empty when unknown.
    fn where_words(&self, w: Site) -> String {
        match w {
            Site::Unknown => String::new(),
            Site::Outside => "outside the town".into(),
            Site::InTown => "in the town".into(),
            Site::Wild(d) => format!("out in the wild to the {}", COMPASS[usize::from(d % 8)]),
            Site::Near(p) => format!("near {}", self.n.place(p)),
            Site::At(p) => format!("at {}", self.n.place(p)),
        }
    }

    /// When, in words; empty when unknown. A vague time follows a comma.
    fn when_words(&self, t: Moment) -> String {
        match t {
            Moment::Unknown => String::new(),
            Moment::Day(d) => self.when(d),
            Moment::ClockHour(hour) => format!(" at {hour}:00"),
            Moment::About(d) => match self.today.saturating_sub(d) {
                0..=6 => ", a few days ago".into(),
                7..=30 => ", some weeks ago".into(),
                _ => ", long ago".into(),
            },
            Moment::Lately => ", not long ago".into(),
            Moment::LongAgo => ", long ago".into(),
        }
    }

    /// The objects after the verb: patient and thing, in the verb's order.
    fn objects(&self, f: &Reading, lx: Lex, feeling: bool, subject: Who, skip: Skip) -> String {
        let patient = if skip.patient || f.patient == Who::Unknown { String::new() } else { self.acc(f.patient, subject) };
        let needs_thing = f.needs(Facet::Thing) && f.verb != "Owe";
        let thing = match f.thing {
            _ if feeling || skip.thing => String::new(),
            Stuff::None if needs_thing && patient.is_empty() && !skip.patient => "something".into(),
            t => self.thing_words(t),
        };
        if lx.prep.is_empty() {
            join(&[&patient, &thing])
        } else if patient.is_empty() {
            thing
        } else {
            join(&[&thing, lx.prep, &patient])
        }
    }

    /// Place and time, as the clipped speaker drops them.
    fn tail(&self, f: &Reading, skip: Skip) -> String {
        let at = if skip.place { String::new() } else { self.where_words(f.place) };
        let when = if skip.time { String::new() } else { self.when_words(f.time) };
        join(&[&at, &when])
    }

    /// The present form agreeing with its subject (I attack, Tom attacks; I am, you are).
    fn present(&self, subject: Who, lx: Lex) -> &'static str {
        match (lx.base, self.me(subject), self.you(subject)) {
            ("be", true, _) => "am",
            ("be", _, true) => "are",
            (_, true, _) | (_, _, true) => lx.base,
            _ => lx.third,
        }
    }

    /// The finite verb: present for a state with no time, past otherwise.
    fn finite(&self, f: &Reading, subject: Who, lx: Lex) -> &'static str {
        if state(f.verb) && f.time == Moment::Unknown {
            self.present(subject, lx)
        } else if lx.base == "be" && self.you(subject) {
            "were"
        } else {
            lx.past
        }
    }

    /// The helping verb for a denial or a question: do, does, did; or a form of be.
    fn aux(&self, f: &Reading, subject: Who, lx: Lex) -> &'static str {
        let now = state(f.verb) && f.time == Moment::Unknown;
        if lx.base == "be" {
            return self.finite(f, subject, lx);
        }
        match (now, self.me(subject) || self.you(subject)) {
            (true, true) => "do",
            (true, false) => "does",
            _ => "did",
        }
    }

    /// A form of "be" for a passive subject.
    fn be(&self, f: &Reading, subject: Who) -> &'static str {
        let now = state(f.verb) && f.time == Moment::Unknown;
        match (now, self.me(subject), self.you(subject)) {
            (true, true, _) => "am",
            (true, _, true) => "are",
            (true, ..) => "is",
            (false, _, true) => "were",
            _ => "was",
        }
    }

    /// True when the frame is said in the passive: nothing is said of the
    /// agent, and the patient is the direct object of the verb.
    fn passive(&self, f: &Reading, lx: Lex) -> bool {
        f.agent == Who::Unknown && lx.prep.is_empty() && f.patient != Who::Unknown && lx.base != "be"
    }

    /// The frame as a clause in its mode. `drop_place` and `drop_time` leave
    /// those roles out, as a clipped speaker does.
    pub(crate) fn sentence(&self, f: &Reading, drop_place: bool, drop_time: bool) -> String {
        let skip = Skip { place: drop_place, time: drop_time, ..Skip::default() };
        let line = match f.mode {
            Stance::Fact => self.affirm(f, skip),
            Stance::Maybe => format!("{} {}", if self.lv == 0 { "maybe" } else { "perhaps" }, self.affirm(f, skip)),
            Stance::Not => self.deny(f, skip),
            Stance::Wants(w) => self.wish(f, w, skip),
            Stance::AsksIf => format!("{}?", self.ask_if(f, skip)),
            Stance::Asks(role) => format!("{}?", self.ask_role(f, role, skip)),
        };
        line.replace(" ,", ",")
    }

    /// "Tom stole bread from Edda at the store yesterday", "Edda was attacked".
    fn affirm(&self, f: &Reading, skip: Skip) -> String {
        let (lx, feeling) = self.lexeme(f);
        let tail = self.tail(f, skip);
        if self.passive(f, lx) {
            let objs = self.objects(f, lx, feeling, f.patient, Skip { patient: true, ..skip });
            return join(&[&self.nom(f.patient), self.be(f, f.patient), lx.part, &objs, &tail]);
        }
        let objs = self.objects(f, lx, feeling, f.agent, skip);
        join(&[&self.nom(f.agent), self.finite(f, f.agent, lx), &objs, &tail])
    }

    /// "Tom did not steal bread from Edda", "Edda was not attacked".
    fn deny(&self, f: &Reading, skip: Skip) -> String {
        let (lx, feeling) = self.lexeme(f);
        let tail = self.tail(f, skip);
        if self.passive(f, lx) {
            let objs = self.objects(f, lx, feeling, f.patient, Skip { patient: true, ..skip });
            return join(&[&self.nom(f.patient), self.be(f, f.patient), "not", lx.part, &objs, &tail]);
        }
        let objs = self.objects(f, lx, feeling, f.agent, skip);
        let verb = if lx.base == "be" { "" } else { lx.base };
        join(&[&self.nom(f.agent), self.aux(f, f.agent, lx), "not", verb, &objs, &tail])
    }

    /// "Edda wants someone to kill the boar", "Edda wants to leave".
    fn wish(&self, f: &Reading, wanter: Who, skip: Skip) -> String {
        let (lx, feeling) = self.lexeme(f);
        let wants = if self.me(wanter) || self.you(wanter) { "want" } else { "wants" };
        let doer = if f.agent == wanter { String::new() } else { self.acc(f.agent, wanter) };
        let objs = self.objects(f, lx, feeling, f.agent, skip);
        join(&[&self.nom(wanter), wants, &doer, "to", lx.base, &objs, &self.tail(f, skip)])
    }

    /// "did Tom steal bread from Edda", "was Edda attacked", "does Edda fear Tom".
    fn ask_if(&self, f: &Reading, skip: Skip) -> String {
        let (lx, feeling) = self.lexeme(f);
        let tail = self.tail(f, skip);
        if self.passive(f, lx) {
            let objs = self.objects(f, lx, feeling, f.patient, Skip { patient: true, ..skip });
            return join(&[self.be(f, f.patient), &self.nom(f.patient), lx.part, &objs, &tail]);
        }
        let objs = self.objects(f, lx, feeling, f.agent, skip);
        let verb = if lx.base == "be" { "" } else { lx.base };
        join(&[self.aux(f, f.agent, lx), &self.nom(f.agent), verb, &objs, &tail])
    }

    /// A question for one role: who, whom, what, how, where or when.
    fn ask_role(&self, f: &Reading, role: Facet, skip: Skip) -> String {
        let (lx, feeling) = self.lexeme(f);
        let verb = if lx.base == "be" { "" } else { lx.base };
        match role {
            Facet::Agent => {
                let who = if f.verb == "Ruin" { "what" } else { "who" };
                let objs = self.objects(f, lx, feeling, Who::Someone, skip);
                join(&[who, self.finite(f, Who::Someone, lx), &objs, &self.tail(f, skip)])
            }
            Facet::Patient => {
                let objs = self.objects(f, lx, feeling, f.agent, Skip { patient: true, ..skip });
                join(&["who", self.aux(f, f.agent, lx), &self.nom(f.agent), verb, &objs, lx.prep, &self.tail(f, skip)])
            }
            Facet::Thing if f.verb == "Feel" => {
                let about = self.acc(f.patient, f.agent);
                join(&["how", self.aux(f, f.agent, lx), &self.nom(f.agent), "feel about", &about])
            }
            Facet::Thing => {
                let objs = self.objects(f, lx, false, f.agent, Skip { thing: true, ..skip });
                join(&["what", self.aux(f, f.agent, lx), &self.nom(f.agent), verb, &objs, &self.tail(f, skip)])
            }
            Facet::Place | Facet::Time => {
                let word = if role == Facet::Place { "where" } else { "when" };
                let skip = Skip { place: skip.place || role == Facet::Place, time: skip.time || role == Facet::Time, ..skip };
                let tail = self.tail(f, skip);
                if self.passive(f, lx) {
                    let objs = self.objects(f, lx, feeling, f.patient, Skip { patient: true, ..skip });
                    return join(&[word, self.be(f, f.patient), &self.nom(f.patient), lx.part, &objs, &tail]);
                }
                let objs = self.objects(f, lx, feeling, f.agent, skip);
                join(&[word, self.aux(f, f.agent, lx), &self.nom(f.agent), verb, &objs, &tail])
            }
        }
    }

    /// The deed as an infinitive with whose deed it is: ("you", "save Boris", false).
    pub(crate) fn infinitive(&self, f: &Reading) -> Option<(String, String, bool)> {
        use world::About;
        if !f.is_deed() || f.agent == Who::Unknown {
            return None;
        }
        let (lx, feeling) = self.lexeme(f);
        let objs = self.objects(f, lx, feeling, f.agent, Skip::default());
        Some((self.nom(f.agent), join(&[lx.base, &objs]), f.wrong()))
    }
}

use kernel::PersonId;
