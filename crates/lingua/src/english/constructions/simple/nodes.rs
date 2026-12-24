//! The nodes of a message: the parts a reading is built from.

use super::*;
use super::super::NOW_PARTS;
use crate::english::families::binding::Said;

impl<'a> B<'a> {
    pub(in super::super) fn node(&self, id: NodeId) -> Option<&'a Node> {
        self.m.nodes.get(id.0 as usize)
    }

    /// The pronoun of an entity that has one, as the subject or the object.
    pub(super) fn pronoun_of(&self, e: &Ent, case: Case, we: bool) -> Option<Pronoun> {
        let speaker = *e == Ent::Speaker || e == self.who.speaker;
        let addressee = *e == Ent::Addressee || e == self.who.addressee;
        if speaker {
            let number = if we { Number::Plural } else { Number::Singular };
            return Some(choose_pronoun(true, false, None, number, case));
        }
        if addressee {
            return Some(choose_pronoun(false, true, None, Number::Singular, case));
        }
        match e {
            Ent::Person(_) => Some(choose_pronoun(false, false, (self.who.sex)(e), Number::Singular, case)),
            Ent::Record(_) => match (self.who.sex)(e) {
                Some(s) => Some(choose_pronoun(false, false, Some(s), Number::Singular, case)),
                None => Some(Pronoun { person: Person::Third, number: Number::Singular, case, sex: None }),
            },
            Ent::Thing(_) | Ent::Place(_) => {
                Some(Pronoun { person: Person::Third, number: Number::Singular, case, sex: None })
            }
            _ => None,
        }
    }

    /// What a node is, as an argument of a clause in this case.
    pub(in super::super) fn got(&self, id: NodeId, case: Case, depth: u8) -> Result<Got, Gap> {
        match self.node(id) {
            None => Err(Gap::Unsupported("a node that is not there")),
            Some(Node::Ev { .. } | Node::Op { .. }) => Err(Gap::TwoPropositions),
            Some(Node::Nx { .. }) => Ok(Got::Skip),
            Some(Node::Nu { n, coins: true }) => Ok(Got::Arg(Arg::Noun(NounGroup {
                det: Det::None,
                // The town writes a price in digits: "3 coins".
                adjectives: if super::super::voice::current().is_some() { vec![super::super::voice::digits(*n)] } else { Vec::new() },
                head: NounHead::Noun("coin"),
                number: if *n == 1 { Number::Singular } else { Number::Plural },
                quantity: if super::super::voice::current().is_some() { None } else { Some(*n) },
                of: None,
                relative: None,
                and: None,
            }))),
            // A number of nothing named ("I need 2."): the number alone (6L8).
            Some(Node::Nu { n, coins: false }) => Ok(Got::Arg(Arg::Noun(NounGroup {
                det: Det::None,
                adjectives: Vec::new(),
                head: NounHead::Name(n.to_string()),
                number: if *n == 1 { Number::Singular } else { Number::Plural },
                quantity: None,
                of: None,
                relative: None,
                and: None,
            }))),
            Some(Node::En(e)) => match e {
                Ent::Unknown => Ok(Got::Skip),
                Ent::Asked => Ok(Got::Asked),
                Ent::Name(k) => match self.m.names.get(*k as usize) {
                    Some(n) => Ok(Got::Arg(named_arg(n.clone()))),
                    None => Err(Gap::Unsupported("a name that the message does not carry")),
                },
                Ent::Desc { concept, count: Some(2), qualities, of: None, given: true }
                    if qualities.is_empty() && legend::name_of(*concept) == "Person" && super::super::voice::current().is_some() =>
                {
                    // The reading of "they": two people, known.
                    Ok(Got::Arg(pronoun_arg(choose_pronoun(false, false, None, Number::Plural, case))))
                }
                Ent::Desc { concept, count: Some(1), qualities, of: None, given: true }
                    if qualities.is_empty() && legend::name_of(*concept) == "Thing" && super::super::voice::current().is_some() =>
                {
                    // "it": the one thing the line itself is about (the weather, the time, a distance).
                    Ok(Got::Arg(pronoun_arg(Pronoun { person: Person::Third, number: Number::Singular, case, sex: None })))
                }
                Ent::Desc { concept, count, qualities, of, given } => {
                    Ok(Got::Arg(Arg::Noun(self.desc(*concept, *count, qualities, *of, *given, depth)?)))
                }
                Ent::Kind(c) => Ok(Got::Arg(Arg::Noun(kind_group(*c, false)?))),
                Ent::Canon(_) => Err(Gap::Unsupported("an entry of the canon has no wording")),
                // An entry of the graph of the world: its word, or what it is, for a speaker who lacks the word (worldread.rs).
                Ent::Entry(k) => Ok(Got::Arg(Arg::Noun(crate::english::worldread::entry_group(*k)?))),
                other => match self.pronoun_of(other, case, false) {
                    Some(p) => Ok(Got::Arg(pronoun_arg(p))),
                    None => Err(Gap::Unsupported("an entity with no pronoun")),
                },
            },
        }
    }

    /// A description as a noun group.
    pub(super) fn desc(
        &self,
        concept: Concept,
        count: Option<u16>,
        qualities: &[Concept],
        of: Option<NodeId>,
        given: bool,
        depth: u8,
    ) -> Result<NounGroup, Gap> {
        if depth > 3 {
            return Err(Gap::Unsupported("descriptions nested too deep"));
        }
        // a beast nobody has made out is written with the count 0: it is "an animal", never "zero boars"
        let unseen = count == Some(0) && legend::get(concept).is_some_and(|e| e.class == legend::Class::Animal);
        let (concept, count) = match legend::concept("Animal").filter(|_| unseen) {
            Some(animal) => (animal, None),
            None => (concept, count),
        };
        // "Tomorrow is Saturday.": a day of the week is a name, with no article
        let weekday = legend::name_of(concept);
        if count.is_none() && qualities.is_empty() && of.is_none() && ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"].contains(&weekday) {
            return Ok(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Name(weekday.to_string()), number: Number::Singular, quantity: None, of: None, relative: None, and: None });
        }
        let set = super::super::voice::current();
        // A thing counted that has no plural of its own is counted in a unit, with a voice or without: "six pieces of wood",
        // "ten measures of wheat" (the town's lexicon says which things are mass).
        let unit_of: Option<(&'static str, &'static str)> = match (count, crate::english::adapt::from_legend(concept)) {
            (Some(_), Some(e)) if crate::english::lexicon::entry(e).mass && e != crate::concepts::Concept::Bread => {
                let mass_word = crate::english::lexicon::noun_word(e, false);
                use crate::concepts::Concept::{Flour, Grain, Wheat};
                Some((if matches!(e, Wheat | Flour | Grain) { "measure" } else { "piece" }, mass_word))
            }
            _ => None,
        };
        let mut lemma = match unit_of {
            Some((_, w)) => w,
            None => noun_lemma(concept, count.is_some()).ok_or(Gap::NoWord(concept))?,
        };
        let mass_lemma = lemma;
        if let Some(s) = set.as_ref() {
            lemma = super::super::voice::speaker_word(lemma, s);
        }
        // `Plural`: more than one with no number said (docs/lingua.md 19.6), worded as a bare plural, or "some" for a request
        let plural = count.is_none() && qualities.iter().any(|q| legend::name_of(*q) == "Plural");
        let mut adjectives = Vec::new();
        for q in qualities.iter().filter(|q| legend::name_of(**q) != "Plural") {
            adjectives.push(adjective(*q).ok_or(Gap::NoWord(*q))?);
        }
        let mut det = if given {
            Det::The
        } else if count.is_none() && super::is_direction(concept) {
            Det::The
        } else if count.is_some() || UNCOUNTABLE.contains(&mass_lemma) || legend::get(concept).is_some_and(|e| e.class == legend::Class::Material) {
            Det::None
        } else {
            Det::A
        };
        let mut quantity = None;
        let mut number = Number::Singular;
        if let Some(n) = count {
            if n == 1 && !given {
                if set.is_some() {
                    // A count of one that was said ("one loaf") is not the article.
                    det = Det::None;
                    quantity = Some(1);
                } else {
                    det = Det::A;
                }
            } else if n == 1 && given && set.is_some() {
                // One singled out and known: "this morning".
                det = Det::This;
            } else if n != 1 {
                quantity = Some(u32::from(n));
                number = Number::Plural;
            }
        }
        if plural {
            det = if given { Det::The } else { Det::None };
            number = Number::Plural;
        }
        if set.is_some() && !given && count.is_none() && self.m.act == Act::Request && det == Det::None && depth == 0 {
            det = Det::Some;
        }
        let mut of_group = None;
        if let Some((unit, word)) = unit_of {
            of_group = Some(Box::new(NounGroup {
                det: Det::None,
                adjectives: Vec::new(),
                head: NounHead::Noun(if let Some(s) = set.as_ref() { super::super::voice::speaker_word(word, s) } else { word }),
                number: Number::Singular,
                quantity: None,
                of: None,
                relative: None,
                and: None,
            }));
            lemma = unit;
        }
        if let Some(o) = of {
            match self.node(o) {
                // "the baker's workshop": a noun owner of one word, with no owner of its own (6L8).
                Some(Node::En(Ent::Desc { concept, given, of: None, count: None | Some(1), .. })) => {
                    let word = ENTRIES.iter().find(|e| e.cat == Cat::Noun && e.concept == Some(*concept)).map(|e| e.lemma).ok_or(Gap::Unsupported("an owner with no noun"))?;
                    det = Det::Genitive(format!("{} {word}", if *given { "the" } else { "a" }));
                }
                Some(Node::En(Ent::Desc { .. })) => {
                    return Err(Gap::Unsupported("an owner that is a noun with an owner or a number"));
                }
                Some(Node::En(Ent::Name(k))) => {
                    let name = self.m.names.get(*k as usize).ok_or(Gap::Unsupported("a name that is not carried"))?;
                    det = Det::Genitive(name.clone());
                }
                Some(Node::En(e)) => match self.pronoun_of(e, Case::Possessive, false) {
                    Some(p) => det = Det::Possessive(p),
                    None => return Err(Gap::Unsupported("an owner that cannot be named")),
                },
                _ => return Err(Gap::Unsupported("an owner that is not an entity")),
            }
        }
        Ok(NounGroup { det, adjectives, head: NounHead::Noun(lemma), number, quantity, of: of_group, relative: None, and: None })
    }

    /// The time of a clause as an adjunct, if it says anything.
    /// Whether a thing had goes unsaid: coins the amount counts ("I have 37 coins."), and the length of what
    /// is no person, which takes it ("The job takes ...").
    pub(in super::super) fn had(&self, concept: &str, theme: Option<NodeId>, amount: Option<NodeId>, agent: Option<NodeId>) -> (bool, bool) {
        let kind = |n: Option<NodeId>| match n.and_then(|n| self.node(n)) {
            Some(Node::En(Ent::Desc { concept, .. })) => Some(*concept),
            _ => None,
        };
        let Some(theme) = kind(theme).filter(|_| concept == "Have") else { return (false, false) };
        let coins = legend::name_of(theme) == "Coin" && matches!(amount.and_then(|n| self.node(n)), Some(Node::Nu { coins: true, .. }));
        let takes = legend::name_of(theme) == "Duration" && kind(agent).is_some_and(|a| !legend::concept("Person").is_some_and(|p| crate::mcl::dict::is_a(a, p)));
        (coins, takes)
    }

    /// The name of an entity that has one: a name the message carries, or a place the talk can name.
    /// What one is told of and is no thing in particular: "told me about something", never "about a thing".
    pub(in super::super) fn something_told(&self, lemma: &str, role: Role, n: NodeId, negative: bool) -> Option<Got> {
        let vague = lemma == "tell" && role == Role::Topic && matches!(self.node(n),
            Some(Node::En(Ent::Desc { concept, of: None, given: false, count: None, qualities })) if qualities.is_empty() && legend::name_of(*concept) == "Thing");
        vague.then(|| Got::Arg(bare_noun(if negative { "anything" } else { "something" })))
    }

    pub(in super::super) fn named(&self, id: NodeId) -> Option<String> {
        match self.node(id) {
            Some(Node::En(Ent::Name(k))) => self.m.names.get(*k as usize).cloned(),
            Some(Node::En(e @ Ent::Place(_))) => (self.who.name)(e),
            _ => None,
        }
    }

    /// "Nobody brings me flour now.": the vague "they" who do not do a deed are nobody.
    pub(in super::super) fn vague_they(&self, concept: Concept, agent: Option<NodeId>) -> bool {
        !crate::mcl::implied::is_state(concept) && legend::name_of(concept) != "Like"
            && matches!(agent.and_then(|n| self.node(n)), Some(Node::En(Ent::Desc { concept, count: Some(2), qualities, of: None, given: true }))
                if legend::name_of(*concept) == "Person" && qualities.is_empty())
    }

    /// "Nobody is ill.": a person not said who, of whom something is denied, is nobody.
    pub(in super::super) fn unnamed_person(&self, subject: Option<NodeId>) -> bool {
        matches!(subject.and_then(|n| self.node(n)), Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false }))
            if legend::name_of(*concept) == "Person" && qualities.is_empty())
    }

    /// "I am working today.": a deed said of the stretch of time that is now is going on.
    pub(in super::super) fn going_on(&self, concept: Concept, attrs: &crate::mcl::Attrs, time: Option<NodeId>) -> bool {
        let now = match time.and_then(|n| self.node(n)) {
            Some(Node::En(Ent::Desc { concept, count, .. })) => {
                let name = legend::name_of(*concept);
                name == "Today" || *count == Some(1) && NOW_PARTS.iter().any(|(n, _)| *n == name)
            }
            _ => false,
        };
        now && attrs.aspect.is_none() && matches!(attrs.modality, Modality::None) && matches!(attrs.tense, None | Some((MTense::Now, _)))
            && !crate::mcl::implied::is_state(concept) && !matches!(legend::name_of(concept), "Like" | "Sell" | "Miss" | "Pray")
    }

    /// "It is a good evening.": a part of the day or the weather with a quality is said of "it".
    pub(in super::super) fn said_of_it(&self, theme: Option<NodeId>, args: &mut [(Function, Arg)]) {
        let Some(Node::En(Ent::Desc { concept, of: None, .. })) = theme.map(|t| self.node(t)).unwrap_or(None) else { return };
        let weather = legend::concept("Weather").is_some_and(|w| crate::mcl::dict::is_a(*concept, w));
        let day = legend::concept("Day").is_some_and(|d| crate::mcl::dict::is_a(*concept, d));
        if !(day || weather) || !args.iter().any(|(f, a)| *f == Function::Complement && matches!(a, Arg::Adj(_))) {
            return;
        }
        let Some(noun) = args.iter().find_map(|(f, a)| match a { Arg::Noun(g) if *f == Function::Subject => Some(g.clone()), _ => None }) else { return };
        for (f, a) in args.iter_mut() {
            match (f, &a) {
                (Function::Subject, _) => *a = pronoun_arg(Pronoun { person: Person::Third, number: Number::Singular, case: Case::Subject, sex: None }),
                (Function::Complement, Arg::Adj(q)) => {
                    let det = if weather { Det::None } else { Det::A };
                    *a = Arg::Noun(NounGroup { det, adjectives: vec![*q], ..noun.clone() });
                }
                _ => {}
            }
        }
    }

    pub(in super::super) fn time(&self, id: NodeId) -> Result<Option<Arg>, Gap> {
        match self.node(id) {
            Some(Node::En(Ent::Asked)) => Ok(Some(placeholder())),
            Some(Node::En(Ent::Unknown) | Node::Nx { .. }) => Ok(None),
            Some(Node::En(Ent::Desc { concept, count, given, .. })) => {
                let name = legend::name_of(*concept);
                // "three days ago": an earlier time with a count of days
                if let (true, Some(n)) = (name == "Earlier", count) {
                    return Ok(crate::marks::ago_words(u32::from(*n)).map(Arg::Adj));
                }
                if name == "ClockHour" {
                    let Some(hour @ 0..=24) = count else { return Err(Gap::Unsupported("an invalid clock hour")); };
                    return Ok(Some(Arg::ClockHour { hour: *hour as u8, until: false }));
                }
                // "this morning": the one part of the day that is now
                if *count == Some(1) && *given {
                    let now = NOW_PARTS.iter().find(|(n, _)| *n == name).map(|(_, w)| *w);
                    if let Some(w) = now {
                        return Ok(Some(Arg::Adj(w)));
                    }
                }
                Ok(TIME_WORDS.iter().find(|(n, _)| *n == name).map(|(_, w)| Arg::Adj(w)))
            }
            Some(Node::Nu { n, coins: false }) => match DAY_WORDS.get(n.saturating_add(1) as usize) {
                Some(w) => Ok(Some(Arg::Adj(w))),
                // The town counts the days in digits: "on day 60".
                None => Ok(Some(Arg::Adj(super::super::voice::day_in_digits(u64::from(*n) + 1)))),
            },
            _ => Err(Gap::Unsupported("a time that is not a day or a part of the day")),
        }
    }
}

/// The slot of the clause a complement stands in, for the binding of the families.
pub(super) fn said_slot(f: &Function) -> Said {
    match f {
        Function::Subject => Said::Subject,
        Function::Object | Function::SecondObject | Function::Complement => Said::Bare,
        Function::Prep(p) => Said::Prep(match p {
            Prep::To => "to",
            Prep::For => "for",
            Prep::About => "about",
            Prep::Near => "near",
            Prep::From => "from",
            Prep::With => "with",
            Prep::At => "at",
            Prep::In => "in",
            Prep::On => "on",
            _ => "",
        }),
    }
}
