//! The clause of a message and its verb group, quality and recipient.

use super::*;
use crate::english::families::binding::{Said, COMPLEMENT_ROLES};
use super::nodes::said_slot;

thread_local! {
    /// Whether the recipient of a verb that takes both forms is said after "to" ("give flour to Hera") and not as the first
    /// object ("give Hera flour"): the other wording of the same message, for a reader that compares lines.
    pub(super) static RECIPIENT_AFTER_TO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with the recipient said after "to" wherever the verb takes both forms (the dative alternation).
pub(in crate::english) fn with_recipient_after_to<T>(f: impl FnOnce() -> T) -> T {
    let before = RECIPIENT_AFTER_TO.with(|c| c.replace(true));
    let out = f();
    RECIPIENT_AFTER_TO.with(|c| c.set(before));
    out
}

impl<'a> B<'a> {
    /// The clause of an event.
    pub(in super::super) fn clause(&self, id: NodeId, negated: bool, shape: &Shape) -> Result<Clause, Gap> {
        let Some(Node::Ev { concept, roles, attrs }) = self.node(id) else {
            return Err(Gap::Unsupported("the proposition is not an event"));
        };
        let get = |r: Role| roles.iter().find(|(k, _)| *k == r).map(|(_, n)| *n);
        let is_asked = |n: NodeId| matches!(self.node(n), Some(Node::En(Ent::Asked)));
        let asked: Vec<Role> = roles.iter().filter(|(_, n)| is_asked(*n)).map(|(r, _)| *r).collect();
        match (shape.kind, asked.len()) {
            (Kind::Wh, 1) => {}
            (Kind::Wh, _) => return Err(Gap::Unsupported("a question that does not ask exactly one thing")),
            (_, 0) => {}
            _ => return Err(Gap::Unsupported("an asked role outside a wh-question")),
        }
        let concept_name = legend::name_of(*concept);
        let theme_node = get(Role::Theme);
        // 5L3b: "What season is it?", "How far is the inn?" (the thing asked is the quality of a season or a
        // distance) and "How long have you lived here?" (an amount of a duration): the asked word is
        // "?season", "?far" or "?long", which the question word takes up ("what season", "how far", "how long").
        let describes = |n: Option<NodeId>, names: &[&str]| {
            n.is_some_and(|n| matches!(self.node(n), Some(Node::En(Ent::Desc { concept, .. })) if names.contains(&legend::name_of(*concept))))
        };
        let season = asked == [Role::Quality] && describes(theme_node, &["Season"]);
        let distance = asked == [Role::Quality] && describes(theme_node, &["Distance"]);
        let (coins, takes) = self.had(concept_name, theme_node, get(Role::Amount), get(Role::Agent));
        let duration = asked == [Role::Amount] && (takes || describes(get(Role::Time), &["Duration"]));
        let asked_word: &'static str = if season {
            "?season"
        } else if distance {
            "?far"
        } else if duration {
            "?long"
        } else {
            "?"
        };
        let name_theme = concept_name == "Have"
            && theme_node.is_some_and(|t| match self.node(t) {
                Some(Node::En(Ent::Desc { concept: c, .. })) => legend::name_of(*c) == "Name",
                Some(Node::En(Ent::Name(_))) => true,
                Some(Node::En(Ent::Asked)) => shape.kind == Kind::Wh,
                _ => false,
            });
        // A feeling is a state ("I'm tired"); "bad" is a quality felt, so "I feel bad", not "I'm bad".
        let feel_be = concept_name == "Feel"
            && get(Role::Quality).is_some_and(|q| {
                !matches!(self.node(q), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Bad")
            });
        let cost_be = concept_name == "Cost" && get(Role::Amount).is_some_and(is_asked);
     if feel_be && get(Role::Patient).is_some() && !describes(get(Role::Quality), &["Angry"]) {
            return Err(Gap::Unsupported("a feeling about someone"));
        }
        // What exists, said of one that is not known: "There is a king.", "There is no king.", "There are wolves in the forest."
        // A definite or named one keeps the verb ("The old mill still exists.").
        let exist_there = concept_name == "Exist"
            && shape.kind == Kind::Statement
            && get(Role::Agent).is_some_and(|a| matches!(self.node(a), Some(Node::En(Ent::Kind(_) | Ent::Entry(_) | Ent::Desc { given: false, of: None, .. }))));
        // "I was born in Ravmere.": the legend's event has no verb, the words are "be born".
        let born = concept_name == "Born";
        let be_like = concept_name == "Be" || born || name_theme || feel_be || cost_be || exist_there;        // What a thing is, said as a kind or as an entry of the world's files: "A wolf is a beast."
        let kind_quality = concept_name == "Be" && get(Role::Quality).is_some_and(|q| matches!(self.node(q), Some(Node::En(Ent::Kind(_) | Ent::Entry(_)))));
        let lemma: &'static str = if be_like {
            "be"
        } else if takes {
            "take"
        } else {
            verb_lemma(*concept).ok_or(Gap::NoWord(*concept))?
        };
        let negative = attrs.negative || negated || shape.negate;
        let said_negative = negative;
        let nobody = negative && shape.kind == Kind::Statement && self.vague_they(*concept, get(Role::Agent));
        let negative = negative && !exist_there && !nobody;
        // The passive (6L1): a statement whose doer is not known and whose thing is known ("The bread was
        // stolen.", "Mara was attacked."): the thing is the subject and the unknown doer is not said.
        // What somebody should or must do is not told in the passive: "Someone should kill the boar."
        let passive = shape.kind == Kind::Statement
            && !matches!(attrs.modality, Modality::Should | Modality::Must)
            && !be_like
            && !intransitive(lemma)
            && get(Role::Agent).is_some_and(|a| matches!(self.node(a), Some(Node::En(Ent::Unknown))))
            && get(Role::Patient).or(theme_node).is_some_and(|t| matches!(self.node(t), Some(Node::En(Ent::Desc { given: true, .. } | Ent::Name(_) | Ent::Person(_) | Ent::Speaker | Ent::Addressee))));
        let mut args: Vec<(Function, Arg)> = Vec::new();
        let mut adjuncts: Vec<(AdjunctKind, Arg)> = Vec::new();

        // The subject.
        let command = shape.kind == Kind::Command
            && get(Role::Agent).is_some_and(|a| matches!(self.node(a), Some(Node::En(e)) if *e == Ent::Addressee || e == self.who.addressee));
        let subject_role = if distance {
            Role::Place
        } else if passive {
            if get(Role::Patient).is_some() { Role::Patient } else { Role::Theme }
        } else if matches!(concept_name, "Be" | "Cost") {
            Role::Theme
        } else {
            Role::Agent
        };
        if name_theme {
            let holder = get(Role::Agent).ok_or(Gap::Unsupported("a name of no one"))?;
            let owner = match self.node(holder) {
                Some(Node::En(e)) => self.pronoun_of(e, Case::Possessive, false).ok_or(Gap::Unsupported("the owner of a name"))?,
                _ => return Err(Gap::Unsupported("the owner of a name")),
            };
            args.push((
                Function::Subject,
                Arg::Noun(NounGroup {
                    det: Det::Possessive(owner),
                    adjectives: Vec::new(),
                    head: NounHead::Noun("name"),
                    number: Number::Singular,
                    quantity: None,
                    of: None,
                    relative: None,
                    and: None,
                }),
            ));
            let t = theme_node.ok_or(Gap::Unsupported("a name that is not there"))?;
            match self.node(t) {
                Some(Node::En(Ent::Asked)) => args.push((Function::Complement, placeholder())),
                Some(Node::En(Ent::Name(_))) => match self.got(t, Case::Subject, 0)? {
                    Got::Arg(a) => args.push((Function::Complement, a)),
                    _ => return Err(Gap::Unsupported("a name that is not there")),
                },
                // "the name of X": the message gives the holder, the world gives the name.
                Some(Node::En(Ent::Desc { of: Some(h), .. })) => {
                    let known = match self.node(*h) {
                        Some(Node::En(e)) => (self.who.name)(e),
                        _ => None,
                    };
                    let name = known.ok_or(Gap::Unsupported("the name of the speaker is not known to the message"))?;
                    args.push((Function::Complement, named_arg(name)));
                }
                _ => return Err(Gap::Unsupported("the name of the speaker is not known to the message")),
            }
        } else if let Some(sn) = get(subject_role) {
            let we = shape.we && matches!(self.node(sn), Some(Node::En(e)) if *e == Ent::Speaker || *e == Ent::Addressee || e == self.who.speaker || e == self.who.addressee);
            let subject = match self.node(sn) {
                Some(Node::En(e)) if we => pronoun_arg(
                    self.pronoun_of(e, Case::Subject, true).ok_or(Gap::Unsupported("a subject with no pronoun"))?,
                ),
                _ if season => pronoun_arg(Pronoun { person: Person::Third, number: Number::Singular, case: Case::Subject, sex: None }),
                // "A wolf is a beast.": a kind said to be a kind is one of them
                Some(Node::En(Ent::Kind(c))) if kind_quality => Arg::Noun(kind_group(*c, true)?),
                _ => match self.got(sn, Case::Subject, 0)? {
                    Got::Arg(a) => a,
                    Got::Asked => placeholder(),
                    Got::Skip => bare_noun(if subject_role == Role::Theme { "something" } else { "someone" }),
                },
            };
            match subject {
                Arg::Noun(mut group) if exist_there && !command => {
                    let number = if group.number == Number::Plural || group.and.is_some() { Number::Plural } else { Number::Singular };
                    if said_negative {
                        group.det = Det::No;
                    }
                    args.push((Function::Subject, there(number)));
                    args.push((Function::Complement, Arg::Noun(group)));
                }
                subject if !command => args.push((Function::Subject, subject)),
                _ => {}
            }
        }

        // The complements and adjuncts, by role.
        let theme_pronoun = theme_node.is_some_and(|t| {
            matches!(self.node(t), Some(Node::En(Ent::Speaker | Ent::Addressee | Ent::Person(_) | Ent::Thing(_) | Ent::Place(_) | Ent::Record(_))))
        });
        let mut recipient: Option<Arg> = None;
        let mut has_second_noun = false;
        for r in Role::ALL {
            let Some(n) = get(r) else { continue };
            if r == subject_role || (name_theme && matches!(r, Role::Agent | Role::Theme)) || ((season || distance) && r == Role::Theme) || (passive && r == Role::Agent) || ((coins || takes) && r == Role::Theme) {
                continue;
            }
            let r = if coins && r == Role::Amount { Role::Theme } else { r };
            // What is believed or learnt is an event: the verb's that-clause ("I believe that the bread is ready.")
            if r == Role::Topic && !be_like && matches!(self.node(n), Some(Node::Ev { .. })) && takes_that(lemma, r) {
                let mut inner = self.clause(n, false, &assert_shape()?)?;
                // the "now" of the line is said once, by the clause that holds this one
                inner.adjuncts.retain(|(k, a)| !(*k == AdjunctKind::Time && matches!(a, Arg::Adj("now"))));
                args.push((Function::Object, Arg::Clause(Box::new(inner), crate::english::plan::Embed::That)));
                continue;
            }
            let got = if matches!(r, Role::Quality | Role::Time | Role::Until) { Got::Skip } else { self.got(n, Case::Object, 0)? };
            // What one sees or kills is one of the kind: "I have never seen a dragon."
            let got = match (got, self.node(n)) {
                (Got::Arg(_), Some(Node::En(Ent::Kind(c)))) if matches!(lemma, "see" | "kill") && matches!(r, Role::Theme | Role::Patient) => {
                    Got::Arg(Arg::Noun(kind_group(*c, true)?))
                }
                (g, _) => g,
            };
            let standing = matches!(lemma, "like" | "sell") && matches!(r, Role::Theme | Role::Patient)
                && matches!(attrs.tense, None | Some((MTense::Now, _))) && matches!(attrs.modality, Modality::None) && get(Role::Recipient).is_none()
                && matches!(self.node(n), Some(Node::En(Ent::Desc { count: None, of: None, given: false, .. })));
            let got = if standing { super::recipient::of_the_kind(got) } else { got };
            let got = self.something_told(lemma, r, n, negative).unwrap_or(got);
            let unknown = matches!(self.node(n), Some(Node::En(Ent::Unknown)));
            if r == Role::Theme && matches!(self.node(n), Some(Node::Nx { .. })) {
                return Err(Gap::Unsupported("a part not understood"));
            }
            match r {
                Role::Agent | Role::Patient | Role::Theme | Role::Topic => {
                    // What is said, told or promised is a clause: when it is the thing asked it is the object, with no "about" left behind.
                    let said = legend::signature(*concept).proposition.contains(&Role::Topic);
                    let object_like = r != Role::Topic || matches!(lemma, "know" | "remember" | "believe" | "learn") || (said && matches!(got, Got::Asked))
                        // "I didn't say a thing.": a verb that takes its topic as an object has a thing so
                        || lemma == "say" && matches!(self.node(n), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Thing");
                    let f = match (r, lemma) {
                        (Role::Patient, "quarrel") => Function::Prep(Prep::With),
                        // "I am angry with you."
                        (Role::Patient, _) if feel_be => Function::Prep(Prep::With),
                        (Role::Theme, "look") => Function::Prep(Prep::For),
                        // a verb whose valency has the role only after a preposition: "wait for Vad"
                        (Role::Patient | Role::Theme, _) if !be_like && role_prep(lemma, r).is_some() => Function::Prep(role_prep(lemma, r).unwrap_or(Prep::For)),
                        // "I don't know of a road.": a kind one knows of, not a thing one knows
                        (Role::Topic, "know") if matches!(self.node(n), Some(Node::En(Ent::Desc { given: false, .. }))) => Function::Prep(Prep::Of),
                        _ if object_like => Function::Object,
                        _ => Function::Prep(Prep::About),
                    };
                    match got {
                        Got::Arg(a) => {
                            if r == Role::Theme || r == Role::Patient {
                                has_second_noun = true;
                            }
                            args.push((f, a));
                        }
                        Got::Asked => {
                            if r == Role::Theme || r == Role::Patient {
                                has_second_noun = true;
                            }
                            args.push((f, placeholder()));
                        }
                        Got::Skip if unknown && r != Role::Topic && !intransitive(lemma) && !be_like => {
                            has_second_noun = true;
                            args.push((f, bare_noun(if negative { "anything" } else { "something" })));
                        }
                        Got::Skip => {}
                    }
                }
                Role::Beneficiary | Role::Side => {
                    let prep = if r == Role::Side { Prep::OnTheSideOf } else { Prep::For };
                    match got {
                        Got::Arg(Arg::Noun(mut group)) if r == Role::Side && matches!(group.head, NounHead::Pronoun(_)) => {
                            if let NounHead::Pronoun(owner) = group.head {
                                group.det = Det::Possessive(owner);
                                group.head = NounHead::Noun("side");
                                group.number = Number::Singular;
                            }
                            args.push((Function::Prep(Prep::On), Arg::Noun(group)));
                        }
                        Got::Arg(a) => args.push((Function::Prep(prep), a)),
                        Got::Asked => args.push((Function::Prep(prep), placeholder())),
                        Got::Skip => return Err(Gap::Unsupported("unknown participant")),
                    }
                }
                Role::Recipient => match got {
                    Got::Arg(a) => recipient = Some(a),
                    Got::Asked => recipient = Some(placeholder()),
                    _ => {}
                },
                Role::Source => match got {
                    // "I left Ravmere.": a verb that takes its source as the object
                    Got::Arg(a) if theme_node.is_none() && takes_object(lemma, Role::Source) => args.push((Function::Object, a)),
                    Got::Arg(a) => args.push((Function::Prep(Prep::From), a)),
                    Got::Asked => args.push((Function::Prep(Prep::From), placeholder())),
                    Got::Skip => {}
                },
                Role::Goal | Role::Place => {
                    let nd = self.node(n);
                    match nd {
                        Some(Node::En(Ent::Record(_) | Ent::Place(_))) if asked.contains(&Role::Source) => {}
                        Some(Node::En(Ent::Record(_))) => adjuncts.push((AdjunctKind::Place, Arg::Adj("here"))),
                        Some(Node::En(e @ Ent::Place(p))) => {
                            let here = !born && super::super::voice::current().is_some_and(|s| s.here == Some(*p));
                            match (self.who.name)(e).filter(|_| !here) {
                                Some(label) => {
                                    let prep = if born || concept_name == "Die" { Prep::In } else if r == Role::Goal || matches!(lemma, "go" | "come") { Prep::To } else { Prep::At };
                                    args.push((Function::Prep(prep), named_arg(label)));
                                }
                                None => adjuncts.push((AdjunctKind::Place, Arg::Adj(if here { "here" } else { "there" }))),
                            }
                        }
                        Some(Node::En(Ent::Desc { concept, of: None, given: true, qualities, count: None }))
                            if r == Role::Place && shape.kind != Kind::Wh && qualities.is_empty() && legend::name_of(*concept) == "Town" => args.insert(0, (Function::Prep(Prep::In), named_arg("town".into()))),
                        Some(Node::En(Ent::Desc { concept, qualities, of: Some(x), .. }))
                            if legend::name_of(*concept) == "Place" && qualities.iter().any(|q| legend::name_of(*q) == "Near") && self.named(*x).is_some() =>
                        {
                            args.extend(self.named(*x).map(|label| (Function::Prep(Prep::Near), named_arg(label))));
                        }
                        // where something is, when the message names no place: away from the talk, "there"
                        Some(Node::En(Ent::Unknown)) if r == Role::Place && be_like && matches!(got, Got::Skip) => adjuncts.push((AdjunctKind::Place, Arg::Adj("there"))),
                        _ => match got {
                            Got::Asked => adjuncts.push((AdjunctKind::Place, placeholder())),
                            Got::Arg(a) => {
                                let prep = match nd {
                                    _ if born => Prep::In,
                                    // one is in an entry of the world, a region: "in heaven"
                                    Some(Node::En(Ent::Entry(_))) if r == Role::Place => Prep::In,
                                    // "I am going to work": a place of a verb of going is where one goes to
                                    Some(Node::En(Ent::Desc { .. } | Ent::Name(_))) if matches!(lemma, "go" | "come") => Prep::To,
                                    Some(Node::En(Ent::Desc { concept: pc, .. })) if r == Role::Place || lemma == "arrive" => place_prep(*pc),
                                    _ if r == Role::Goal => Prep::To,
                                    _ => Prep::At,
                                };
                                args.push((Function::Prep(prep), a));
                            }
                            Got::Skip => {}
                        },
                    }
                }
                Role::Time => {
                    // "How often do I come here?": the time asked of a habit is its frequency (docs/lingua.md 19.6)
                    if is_asked(n) && attrs.aspect == Some(Aspect::Habit) {
                        adjuncts.push((AdjunctKind::Time, placeholder_word("?often")));
                    } else if let Some(a) = self.time(n)? {
                        adjuncts.push((AdjunctKind::Time, a));
                    }
                }
                // "until tomorrow" (6L8)
                Role::Until => match self.time(n)? {
                    Some(Arg::Adj(w)) => adjuncts.push((AdjunctKind::Time, Arg::Adj(until_word(w)))),
                    Some(Arg::ClockHour { hour, .. }) =>
                        adjuncts.push((AdjunctKind::Time, Arg::ClockHour { hour, until: true })),
                    Some(a) => adjuncts.push((AdjunctKind::Time, a)),
                    None => {}
                },
                Role::Instrument => match got {
                    Got::Arg(a) => args.push((Function::Prep(Prep::With), a)),
                    Got::Asked => adjuncts.push((AdjunctKind::Manner, placeholder())),
                    _ => {}
                },
                Role::Cause | Role::Purpose => match got {
                    Got::Arg(a) if r == Role::Purpose => args.push((Function::Prep(Prep::For), a)),
                    Got::Asked => adjuncts.push((AdjunctKind::Reason, placeholder())),
                    Got::Skip => {}
                    _ => return Err(Gap::Unsupported("a cause")),
                },
                Role::Amount => {
                    // "I've lived here for 17 years.": a number of a duration counts years (5L3b, 4S4)
                    let got = match (&got, self.node(n), describes(get(Role::Time), &["Duration"])) {
                        (Got::Arg(_), Some(Node::Nu { n: k, coins: false }), true) => Got::Arg(Arg::Noun(NounGroup {
                            det: Det::None,
                            adjectives: Vec::new(),
                            head: NounHead::Name(if *k == 1 { "a year".to_string() } else { format!("{k} years") }),
                            number: if *k == 1 { Number::Singular } else { Number::Plural },
                            quantity: None,
                            of: None,
                            relative: None,
                            and: None,
                        })),
                        _ => got,
                    };
                    let f = if be_like || duration {
                        Function::Complement
                    } else if matches!(lemma, "cost" | "pay" | "owe") || takes_object(lemma, Role::Amount) {
                        Function::Object
                    } else {
                        Function::Prep(Prep::For)
                    };
                    match got {
                        Got::Arg(a) => {
                            has_second_noun |= f == Function::Object;
                            args.push((f, a));
                        }
                        Got::Asked => {
                            has_second_noun |= f == Function::Object;
                            args.push((f, if duration { placeholder_word(asked_word) } else { placeholder() }));
                        }
                        _ => {}
                    }
                }
                Role::Quality => {
                    // The town's speaker says of its own state "I am well" (the message's Good is both).
                    let well = concept_name == "Feel"
                        || (concept_name == "Be" && super::super::voice::current().is_some() && theme_node.is_some_and(|t| matches!(self.node(t), Some(Node::En(Ent::Speaker)))));
                    // "I am Ada." is a name told, not a quality: only a place or a kind is said to be a name.
                    if matches!(self.node(n), Some(Node::En(Ent::Name(_)))) && !theme_node.is_some_and(|t| matches!(self.node(t), Some(Node::En(Ent::Desc { .. })))) {
                        return Err(Gap::Unsupported("a quality that is not a description"));
                    }
                    if season || distance {
                        args.push((Function::Complement, placeholder_word(asked_word)));
                    } else if let Some(a) = self.quality(n, well, asked.contains(&Role::Theme))? {
                        args.push((Function::Complement, a));
                    }
                }
            }
        }
        if born {
            args.push((Function::Complement, Arg::Adj("born")));
        }
        // A present that is said of this moment and of no state: "They don't bring me wood now."
        if super::super::voice::current().is_some() && matches!(attrs.tense, Some((MTense::Now, _))) && attrs.aspect.is_none() && !crate::mcl::implied::is_state(*concept) && !matches!(concept_name, "Like" | "Sell" | "Miss" | "Pray") && get(Role::Time).is_none() && !command && matches!(attrs.modality, Modality::None) {
            adjuncts.push((AdjunctKind::Time, Arg::Adj("now")));
        }
        if let Some(a) = recipient {
            let asked_recipient = matches!(&a, Arg::Noun(NounGroup { head: NounHead::Noun("?"), .. }));
            let f = self.recipient_function(lemma, has_second_noun, theme_pronoun, asked_recipient);
            // Before the other prepositional complements: "sell it to me for three coins".
            let at = args.iter().position(|(g, _)| matches!(g, Function::Prep(_))).unwrap_or(args.len());
            args.insert(at, (f, a));
        }
        // One lossless clause per binding: a role of a view that its family binds to a prepositional complement (a
        // source, an amount, a beneficiary) is not dropped. A role not known or asked is said as such, not here.
        if !passive {
            let table = crate::english::attach::table();
            if let Some(view) = table.view_of_concept(*concept) {
                let present: Vec<Role> = roles
                    .iter()
                    .filter(|(r, n)| {
                        COMPLEMENT_ROLES.contains(r) && !matches!(self.node(*n), Some(Node::En(Ent::Unknown | Ent::Asked) | Node::Nx { .. }))
                    })
                    .map(|(r, _)| *r)
                    .collect();
                // the one that exists is the agent, said after the "there" as the complement
                                let said: Vec<Said> = args.iter().map(|(f, _)| if exist_there && *f == Function::Complement { Said::Subject } else { said_slot(f) }).collect();
                if table.binding().lost(view, &present, &said).is_some() {
                    return Err(Gap::Unsupported("a role of its family that the clause leaves unsaid"));
                }
            }
        }
        if nobody {
            args.iter_mut().filter(|(f, _)| *f == Function::Subject).for_each(|(_, a)| *a = named_arg("nobody".into()));
        }
        // A family or a spouse stays singular even under negation.
        let kin_whole = describes(theme_node, &["Family", "Spouse"]);
        // A deed that was not done ("I did not post a notice.") is no lack: only what is lacked now is said in the plural.
        let was = matches!(attrs.tense, Some((MTense::Past, _)));
        if negative && super::super::voice::current().is_some() && !kin_whole && !was {
            for (f, a) in args.iter_mut() {
                if let (Function::Object, Arg::Noun(g)) = (f, a) {
                    if g.det == Det::A && g.quantity.is_none() && matches!(g.head, NounHead::Noun(_)) && g.of.is_none() {
                        g.det = Det::None;
                        g.number = Number::Plural;
                    }
                }
            }
        }
        // Objects and complements before prepositional complements; the order rules do the rest.
        args.sort_by_key(|(f, _)| match f {
            Function::Subject => 0,
            Function::SecondObject => 1,
            Function::Object => 2,
            Function::Complement => 3,
            Function::Prep(_) => 4,
        });

        // The verb group.
        let mut verb = self.verb_group(lemma, attrs, negative, shape, command)?;
        verb.passive = passive;
        verb.progressive |= self.going_on(*concept, attrs, get(Role::Time));
        self.idioms(concept_name, theme_node, &mut verb, &mut args, adjuncts.is_empty());
        if duration && !takes {
            // "How long have you lived in this town?"
            if verb.tense == Tense::Present {
                verb.perfect = true;
            }
            for (f, a) in args.iter_mut() {
                if let (Function::Prep(_), Arg::Noun(g)) = (f, a) {
                    if g.det == Det::The {
                        g.det = Det::This;
                    }
                }
            }
        }
        let kind = match shape.kind {
            // "Who is the mayor?": the thing asked is a person, said of a person.
            Kind::Wh if asked[0] == Role::Theme && who_is_asked(self, get(Role::Quality)) => ClauseType::Wh(Role::Agent),
            Kind::Wh if asked[0] == Role::Agent && concept_name == "Frighten" => ClauseType::Wh(Role::Theme),
            Kind::Wh => ClauseType::Wh(asked[0]),
            Kind::YesNo => ClauseType::YesNo,
            Kind::Command if command => ClauseType::Command,
            _ => ClauseType::Statement,
        };
        Ok(Clause { kind, verb, args, adjuncts, joined: Vec::new() })
    }

    /// A quality of the subject, as a complement.
    pub(super) fn quality(&self, id: NodeId, feel: bool, definite: bool) -> Result<Option<Arg>, Gap> {
        match self.node(id) {
            Some(Node::En(Ent::Asked)) => Ok(Some(placeholder())),
            Some(Node::En(Ent::Unknown)) | Some(Node::Nx { .. }) => Ok(None),
            // "The inn is The Ember Plow.": what a place is called.
            Some(Node::En(Ent::Name(k))) => {
                let name = self.m.names.get(*k as usize).ok_or(Gap::Unsupported("a name that the message does not carry"))?;
                Ok(Some(Arg::Noun(NounGroup {
                    det: Det::None,
                    adjectives: Vec::new(),
                    head: NounHead::Name(name.clone()),
                    number: Number::Singular,
                    quantity: None,
                    of: None,
                    relative: None,
                    and: None,
                })))
            }
            // What a thing is: one of a kind of the legend, or one of an entry of the world's files.
            Some(Node::En(Ent::Kind(c))) => Ok(Some(Arg::Noun(kind_group(*c, true)?))),
            Some(Node::En(Ent::Entry(k))) => Ok(Some(Arg::Noun(crate::english::worldread::entry_group(*k)?))),
            Some(Node::En(Ent::Desc { concept, count, qualities, of, given })) => {
                if feel && legend::name_of(*concept) == "Good" {
                    return Ok(Some(Arg::Adj("well")));
                }
                if let Some(w) = adjective(*concept) {
                    return Ok(Some(Arg::Adj(w)));
                }
                if noun_lemma(*concept, false).is_some() {
                    let mut g = self.desc(*concept, *count, qualities, *of, *given, 0)?;
                    if definite {
                        g.det = Det::The;
                    }
                    return Ok(Some(Arg::Noun(g)));
                }
                Err(Gap::NoWord(*concept))
            }
            _ => Err(Gap::Unsupported("a quality that is not a description")),
        }
    }

    /// The verb group from the attributes of the event and the act.
    pub(in super::super) fn verb_group(
        &self,
        lemma: &'static str,
        attrs: &crate::mcl::Attrs,
        negative: bool,
        shape: &Shape,
        command: bool,
    ) -> Result<VerbGroup, Gap> {
        if command {
            return Ok(VerbGroup {
                lemma,
                tense: Tense::Present,
                perfect: false,
                progressive: false,
                passive: false,
                modal: None,
                negative,
            });
        }
        let given = attrs.tense.map(|(t, _)| t);
        let mut tense = match given {
            Some(MTense::Past) => Tense::Past,
            Some(MTense::Future) => Tense::Future,
            Some(MTense::Now) | None => Tense::Present,
        };
        if shape.future && tense == Tense::Present {
            tense = Tense::Future;
        }
        let modal = match attrs.modality {
            Modality::None => shape.modal.clone(),
            Modality::May => Some(Modal::May),
            Modality::Can => Some(Modal::Can),
            Modality::Must => Some(Modal::Must),
            Modality::Should => Some(Modal::Should),
            Modality::Intend => {
                if tense == Tense::Present {
                    tense = Tense::Future;
                }
                None
            }
        };
        let mut perfect = false;
        if modal.is_some() {
            match (tense.clone(), modal.clone()) {
                (Tense::Future, _) => tense = Tense::Present,
                (Tense::Past, Some(Modal::Should | Modal::Must | Modal::May)) => {
                    tense = Tense::Present;
                    perfect = true;
                }
                _ => {}
            }
        }
        let progressive = matches!(attrs.aspect, Some(Aspect::Ongoing | Aspect::DoneOngoing));
        // a done event in the present is the present perfect; in the past it is the simple past, by the convention of
        // the worked lines ("I arrived here in the morning." is past and done), so the plain past perfect has no form
        // yet; done and ongoing is the perfect in both ("I had been waiting.", 6L1)
        if attrs.aspect == Some(Aspect::DoneOngoing) || (attrs.aspect == Some(Aspect::Done) && tense != Tense::Past) {
            perfect = true;
        }
        Ok(VerbGroup { lemma, tense, perfect, progressive, passive: false, modal, negative })
    }
}
