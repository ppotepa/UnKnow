//! English implementation of the language-neutral MCL port.

use crate::mcl::{self, Context, Manner, Message, Record};
use crate::plan::{Candidate, Clarification, ClarificationStyle, ClarificationWords, Gap, LanguagePort, Link, ListenerReading, Readings, TurnPart, TurnReadings, Wording};

use super::{adapt, Engine, LanguageContext, LanguageEngine, Reading, Register, Role, Variation};

/// The application supplies this adapter's vocabulary, names and speaker settings.
pub struct English<'a> {
    settings: Option<&'a LanguageContext>,
    variation: Variation,
    /// Days between the day the message's day words were meant and the day of telling.
    told_days: u16,
}

impl<'a> English<'a> {
    pub fn new(settings: &'a LanguageContext) -> Self {
        Self { settings: Some(settings), variation: Variation::default(), told_days: 0 }
    }

    pub fn without_settings() -> Self {
        Self { settings: None, variation: Variation::default(), told_days: 0 }
    }

    /// Words the messages as told this many days after their day words were meant ("today" said the next day is
    /// "yesterday"). The message has no hour of saying; the town passes the days between.
    pub fn with_told_days(mut self, days: u16) -> Self {
        self.told_days = days;
        self
    }

    pub fn with_variation(mut self, variation: Variation) -> Self {
        self.variation = variation;
        self
    }

    /// True when realisation will receive the same plan after the MCL round-trip.
    pub fn preserves_plan(message: &Message, plan: &super::SpeechPlan) -> bool {
        super::speech::plan_of_message(message, plan.register).as_ref() == Some(plan)
    }

    /// The wording of a message, a thing named in a part before (`earlier`) said as "it" when it is the only one.
    fn word_with(&self, message: &Message, context: &Context, manner: Manner, earlier: &[super::Concept]) -> Option<Wording> {
        message.validate().ok()?;
        let retold = super::told::retold(message, self.told_days);
        let message = &retold;
        let register = match manner.register {
            mcl::Register::Plain => Register::Plain,
            mcl::Register::Warm => Register::Warm,
            mcl::Register::Curt => Register::Curt,
            mcl::Register::Polite => Register::Polite,
        };
        let settings = self.context(context);
        // Render participant roles directly from the selected
        // graph directly and decline if the speaker cannot express the complete clause.
        if message.nodes.iter().any(|node| matches!(node, mcl::Node::Ev { roles, .. }
            if roles.iter().any(|(r, _)| matches!(r, mcl::Role::Side | mcl::Role::Beneficiary)))) {
            if manner.cut_off || manner.broken || !self.variation.profile.says(message) {
                return None;
            }
            let says = |concept| settings.says.iter().any(|word| word.mcl() == concept);
            for node in &message.nodes {
                match node {
                    mcl::Node::Ev { concept, .. } | mcl::Node::En(mcl::Ent::Kind(concept)) if !says(*concept) => return None,
                    mcl::Node::En(mcl::Ent::Desc { concept, qualities, .. }) if !says(*concept) || qualities.iter().any(|q| !says(*q)) => return None,
                    _ => {}
                }
            }
            use super::constructions::{nobody, Who};
            let sex = |_: &mcl::Ent| None;
            let who = Who { speaker: &mcl::Ent::Speaker, addressee: &mcl::Ent::Addressee, sex: &sex, name: &nobody };
            let style = super::compose::Style { contract: register != Register::Curt };
            let text = super::manner::say_manner(message, &who, style, manner).ok()?;
            return (!text.trim().is_empty()).then_some(Wording { text, lost: Vec::new() });
        }
        let Some(mut plan) = super::speech::plan_of_message(message, register) else {
            return self.word_pair(message, context, manner, earlier);
        };
        if let Some(content) = &mut plan.utt.content {
            pronoun_for(content, earlier);
        }
        if super::speech::age_wording_request(&plan).is_some() {
            let mut plan = plan;
            if let Some(content) = &mut plan.utt.content {
                content.brief_age = manner.brevity > 0;
            }
            let age = super::realize::realize_composed(&plan, &settings, Variation::default(), 0)?;
            return Some(Wording { text: age.text, lost: age.lost.into_iter().map(role).collect() });
        }
        let whole = Engine.realize_varied(&plan, &settings, self.variation);
        let lost: Vec<_> = whole.lost.into_iter().map(role).collect();
        let mut text = whole.text;
        if lost.is_empty() && super::manner::speech(manner) != super::manner::Speech::Whole {
            use super::constructions::{nobody, Who};
            let sex = |_: &mcl::Ent| None;
            let who = Who {
                speaker: &mcl::Ent::Speaker,
                addressee: &mcl::Ent::Addressee,
                sex: &sex,
                name: &nobody,
            };
            let style = super::compose::Style { contract: register != Register::Curt };
            if let Ok(worded) = super::manner::say_manner(message, &who, style, manner) {
                if !worded.trim().is_empty() {
                    text = worded;
                }
            }
        }
        (!text.trim().is_empty()).then_some(Wording { text, lost })
    }

    /// A message of two events side by side ("I sell bread and flour"): each event is worded alone and the words
    /// they do not share are joined. None when the message is no such pair, an event cannot be said whole, or the
    /// two wordings differ in more than one stretch.
    fn word_pair(&self, message: &Message, context: &Context, manner: Manner, earlier: &[super::Concept]) -> Option<Wording> {
        let Some(mcl::Node::Op { op, args }) = message.nodes.first() else { return None };
        let joiner = match op {
            mcl::Op::And => "and",
            mcl::Op::Before => "and then",
            _ => return None,
        };
        let [first, second] = args.as_slice() else { return None };
        let half = |at: &mcl::NodeId| -> Option<Message> {
            let part = mcl::profile::with_root(message, *at);
            part.validate().ok()?;
            Some(part)
        };
        let (a, b) = (half(first)?, half(second)?);
        let (a, b) = (self.word_with(&a, context, manner, earlier)?, self.word_with(&b, context, manner, earlier)?);
        if !a.lost.is_empty() || !b.lost.is_empty() {
            return None;
        }
        Some(Wording { text: merged(&a.text, &b.text, joiner)?, lost: Vec::new() })
    }

    fn context(&self, context: &Context) -> LanguageContext {
        let mut settings = self.settings.cloned().unwrap_or_else(LanguageContext::everything);
        if settings.here.is_none() {
            settings.here = context.records.iter().find_map(|r| match r {
                Record::SelfRec { place, .. } => Some(*place),
                _ => None,
            });
        }
        settings
    }
}

/// Two sentences that differ in one stretch, as one sentence that says the stretches joined: "I sell bread." and
/// "I sell flour." give "I sell bread and flour."; for "and then" the stretch starts at its preposition ("I went to
/// the mill and then to the inn."). None when they differ in more than one stretch.
fn merged(a: &str, b: &str, joiner: &str) -> Option<String> {
    let mark = a.trim_end().chars().last().filter(|c| matches!(c, '.' | '!' | '?'));
    if b.trim_end().chars().last().filter(|c| matches!(c, '.' | '!' | '?')) != mark {
        return None;
    }
    let strip = |t: &'_ str| -> Vec<String> { t.trim_end().trim_end_matches(['.', '!', '?']).split_whitespace().map(str::to_string).collect() };
    let (wa, wb) = (strip(a), strip(b));
    let shortest = wa.len().min(wb.len());
    let mut head = wa.iter().zip(&wb).take_while(|(x, y)| x == y).count();
    let mut tail = wa.iter().rev().zip(wb.iter().rev()).take_while(|(x, y)| x == y).count();
    tail = tail.min(shortest - head.min(shortest));
    if head + tail >= wa.len() || head + tail >= wb.len() {
        return None;
    }
    if joiner == "and then" {
        // the stretch starts at the preposition that opens it
        let preps = ["to", "in", "at", "on", "for", "from", "with", "into", "about"];
        if let Some(p) = (0..head).rev().find(|&i| preps.contains(&wa[i].as_str())) {
            head = p;
        }
    }
    let mut words: Vec<String> = wa[..head].to_vec();
    words.extend(wa[head..wa.len() - tail].iter().cloned());
    words.push(joiner.to_string());
    words.extend(wb[head..wb.len() - tail].iter().cloned());
    words.extend(wa[wa.len() - tail..].iter().cloned());
    let mut text = words.join(" ");
    if let Some(m) = mark {
        text.push(m);
    }
    Some(text)
}

/// The things the message names, as English concepts: its descriptions of things with no count.
fn things_of(message: &Message) -> Vec<super::Concept> {
    use crate::mcl::legend::{self, Class};
    let mut out: Vec<super::Concept> = Vec::new();
    for node in &message.nodes {
        let mcl::Node::En(mcl::Ent::Desc { concept, count: None, .. }) = node else { continue };
        if !matches!(legend::get(*concept).map(|e| e.class), Some(Class::Thing | Class::Material | Class::Animal)) {
            continue;
        }
        if let Some(c) = adapt::from_legend(*concept) {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// Says a known thing that an earlier part of the turn named as "it", when it was the only thing named
/// and the clause names it once. Persons are never changed: the message has no sex to choose "he" or "she" by.
fn pronoun_for(content: &mut super::Content, earlier: &[super::Concept]) {
    use super::{Arg, Det};
    let [only] = earlier else { return };
    let is_it = |arg: &Arg| matches!(arg, Arg::Thing { concept, det: Det::The | Det::This | Det::That, .. } if concept == only);
    let named = [&content.agent, &content.patient, &content.thing, &content.owner, &content.place].into_iter().filter(|a| is_it(a)).count();
    if named != 1 {
        return;
    }
    for arg in [&mut content.agent, &mut content.patient, &mut content.thing] {
        if is_it(arg) {
            *arg = Arg::Third(2);
        }
    }
}

/// The message without the roles of its event that a language cannot say, or none when it is no longer valid.
fn without_roles(message: &Message, lost: &[mcl::Role]) -> Option<Message> {
    let mut out = message.clone();
    let Some(mcl::Node::Ev { roles, .. }) = out.nodes.first_mut() else { return None };
    roles.retain(|(r, _)| !lost.contains(r));
    let out = out.canonical();
    out.validate().ok()?;
    Some(out)
}

/// The text of a part said with its link in words. A link is said only when it is given.
fn linked(text: &str, link: Link, names: &[String]) -> String {
    let lead = match link {
        Link::First | Link::Next => return text.to_string(),
        Link::Contrast => "But ",
        Link::Reason => "That's why ",
        Link::Correction => "No, ",
        Link::Resume => "As I was saying, ",
    };
    let first = text.split(|c: char| !c.is_alphanumeric() && c != '\'').next().unwrap_or("");
    let keeps = first == "I" || first.starts_with("I'") || names.iter().any(|n| n.split(' ').next() == Some(first));
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if !keeps => format!("{lead}{}{}", c.to_lowercase(), chars.as_str()),
        _ => format!("{lead}{text}"),
    }
}

pub(super) fn role(role: Role) -> mcl::Role {
    match role {
        Role::Agent => mcl::Role::Agent,
        Role::Patient => mcl::Role::Patient,
        Role::Thing | Role::Owner => mcl::Role::Theme,
        Role::Place => mcl::Role::Place,
        Role::Time => mcl::Role::Time,
        Role::Qty => mcl::Role::Amount,
    }
}

fn add_gap(out: &mut Readings, gap: Gap) {
    if !out.gaps.contains(&gap) {
        out.gaps.push(gap);
    }
}

fn add_reading(out: &mut Readings, span: (usize, usize), reading: &Reading, confidence: u8) {
    let source = span.0..span.1;
    let (meaning, loss) = adapt::reading_to_mcl(reading);
    if !loss.0.is_empty() || meaning.validate().is_err() {
        add_gap(out, Gap::Conversion(source));
        return;
    }
    if let Some(previous) = out.candidates.iter_mut().find(|c| c.source == source && c.meaning == meaning) {
        previous.confidence = previous.confidence.max(confidence);
    } else {
        out.candidates.push(Candidate { source, meaning, confidence });
    }
}

/// What the analysis of a line gives as readings and gaps, the older way (candidates, one for each reading).
pub(super) fn readings_of(text: &str, analysis: &super::Analysis) -> Readings {
    let mut result = Readings::default();
    let range = |(start, end)| start..end;
    result.gaps.extend(analysis.unknown.iter().copied().map(|s| Gap::Unknown(range(s))));
    result.gaps.extend(analysis.class_only.iter().copied().map(|s| Gap::ClassOnly(range(s))));
    result.gaps.extend(analysis.missing.iter().copied().map(|r| Gap::Missing(role(r))));
    result.gaps.extend(analysis.unsupported.map(|s| Gap::Unsupported(range(s))));
    if analysis.ambiguous_ref {
        result.gaps.push(Gap::AmbiguousReference);
    }

    if analysis.seq.messages.is_empty() {
        for reading in &analysis.readings {
            add_reading(&mut result, (0, text.len()), reading, reading.confidence);
        }
    } else {
        for entry in &analysis.seq.messages {
            if let Some(reading) = &entry.reading {
                add_reading(&mut result, entry.span, reading, reading.confidence);
            }
            for &span in &entry.unknown {
                add_gap(&mut result, Gap::Unknown(range(span)));
            }
            if entry.unsupported || entry.reading.is_none() && entry.unknown.is_empty() {
                add_gap(&mut result, Gap::Unsupported(range(entry.span)));
            }
        }
        for choice in &analysis.seq.choices {
            if let Some(entry) = analysis.seq.messages.get(choice.message) {
                for alternative in &choice.alternatives {
                    add_reading(&mut result, entry.span, &alternative.reading, alternative.score);
                }
                if choice.ask {
                    add_gap(&mut result, Gap::AmbiguousReading(range(entry.span)));
                }
            }
        }
    }
    result
}

impl LanguagePort for English<'_> {
    fn read_direct(&self, text: &str, _: &Context) -> Readings {
        let line = text.trim();
        let start = text.len() - text.trim_start().len();
        let body = line.strip_suffix('?').unwrap_or(line);
        let mut words = body.split_whitespace();
        let mut result = Readings::default();
        // The same limit as every other path: a line of more content words than the chart reads gives no direct reading.
        if let Some((from, to)) = super::graph::over_limit(text) {
            add_gap(&mut result, Gap::Unsupported(from..to));
            return result;
        }
        if let Some(super::dialogue::Form::Courtesy(act)) = super::dialogue::construction(line) {
            let analysis = super::moves::courtesy(act);
            if let Some(reading) = analysis.readings.first() {
                add_reading(&mut result, (start, start + line.len()), reading, reading.confidence);
            }
            return result;
        }
        if words.clone().next().is_some_and(|head| head.eq_ignore_ascii_case("where")) {
            let mut clause = words.clone();
            let from_routine = clause.nth(1).is_some_and(|word| word.eq_ignore_ascii_case("do"))
                && clause.next().is_some_and(|word| word.eq_ignore_ascii_case("you"));
            if let (true, Some(verb), None) = (from_routine, clause.next(), clause.next()) {
                if let Some(reading) = super::speech::personal_place_query(&verb.to_ascii_lowercase()) {
                    add_reading(&mut result, (start, start + line.len()), &reading, reading.confidence);
                    return result;
                }
            }
            if let Some(super::dialogue::Form::Route { query: super::dialogue::Route::Location, destination: Some(destination) }) =
                super::dialogue::construction(line)
            {
                let analysis = super::moves::route(super::dialogue::Route::Location, destination);
                if let Some(reading) = analysis.readings.first() {
                    add_reading(&mut result, (start, start + line.len()), reading, reading.confidence);
                }
            }
            return result;
        }
        let reading = match (words.next(), words.next(), words.next(), words.next(), words.next(), words.next()) {
            (Some(first), Some(second), Some(third), Some(fourth), None, None)
                if first.eq_ignore_ascii_case("how") && second.eq_ignore_ascii_case("old") =>
                super::speech::age_query(&fourth.to_ascii_lowercase(), &third.to_ascii_lowercase()),
            (Some(first), Some(second), Some(third), Some(fourth), None, None)
                if first.eq_ignore_ascii_case("what") && second.eq_ignore_ascii_case("do") && fourth.eq_ignore_ascii_case("do") =>
                super::speech::occupation_query(&third.to_ascii_lowercase()),
            (Some(first), Some(second), Some(third), Some(fourth), None, None)
                if first.eq_ignore_ascii_case("what") && second.eq_ignore_ascii_case("did")
                    && third.eq_ignore_ascii_case("you") && fourth.eq_ignore_ascii_case("say") =>
                super::moves::previous_words().readings.into_iter().next(),
            (Some(first), Some(subject), Some(verb), Some(article), Some(relation), None)
                if first.eq_ignore_ascii_case("do") && verb.eq_ignore_ascii_case("have") && article.eq_ignore_ascii_case("a") =>
                super::speech::kinship_query(&subject.to_ascii_lowercase(), &relation.to_ascii_lowercase()),
            _ => None,
        };
        if let Some(reading) = reading {
            add_reading(&mut result, (start, start + line.len()), &reading, reading.confidence);
        } else {
            use super::dialogue::{Form, Goods};
            if let Some(Form::Goods { action: action @ (Goods::Available | Goods::Stock | Goods::Price), item: Some(item), count: None }) =
                super::dialogue::construction(line)
            {
                let analysis = super::moves::goods(action, item, None, None);
                if let Some(reading) = analysis.readings.first() {
                    add_reading(&mut result, (start, start + line.len()), reading, reading.confidence);
                }
            }
        }
        result
    }

    fn clarify(&self, line: &str, request: Clarification<'_>, style: ClarificationStyle) -> Option<ClarificationWords> {
        super::clarify::wording(line, request, style)
    }

    fn unmodelled_goods(&self, line: &str, request: Clarification<'_>) -> bool {
        super::clarify::unmodelled_goods(line, request)
    }

    fn read(&self, text: &str, context: &Context) -> Readings {
        readings_of(text, &Engine.analyze(text, &self.context(context)))
    }

    fn read_turn(&self, text: &str, context: &Context) -> TurnReadings {
        super::turns::read_turn(text, &self.context(context)).0
    }

    fn read_listener(&self, text: &str, context: &Context, listener: &LanguageContext) -> (TurnReadings, super::Analysis) {
        // The listener's vocabulary and referents govern both projections.
        if listener.here.is_none() && !context.records.is_empty() {
            return super::turns::read_turn(text, &English::new(listener).context(context));
        }
        super::turns::read_turn(text, listener)
    }

    fn read_for_listener(&self, text: &str, context: &Context, listener: &LanguageContext) -> ListenerReading {
        let (turns, analysis) = self.read_listener(text, context, listener);
        ListenerReading { turns, hints: super::compat::hints_of(&analysis), attached: super::compat::attach(analysis) }
    }

    fn word_in_turn(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.settings?;
        self.word(message, context, manner)
    }

    fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.word_with(message, context, manner, &[])
    }

    fn led(&self, text: &str, link: Link, names: &[String]) -> String {
        linked(text, link, names)
    }

    fn word_turn(&self, parts: &[TurnPart<'_>], context: &Context, manner: Manner) -> Option<Vec<Wording>> {
        self.settings?;
        let mut said: Vec<Wording> = Vec::with_capacity(parts.len());
        // the things named in the parts so far
        let mut named: Vec<super::Concept> = Vec::new();
        for part in parts {
            let mut wording = self.word_with(part.message, context, manner, &named)?;
            let mut expressed = part.message;
            let shorter;
            if !wording.lost.is_empty() {
                // the shorter plain sentence that says what can be said; a part that cannot be said is none for the turn
                let lost = wording.lost.clone();
                shorter = without_roles(part.message, &lost)?;
                expressed = &shorter;
                wording = self.word_with(&shorter, context, manner, &named)?;
                if !wording.lost.is_empty() {
                    return None;
                }
                wording.lost = lost;
            }
            wording.text = linked(&wording.text, part.link, &part.message.names);
            // Only a noun actually said may license a pronoun in a later move.
            for concept in things_of(expressed) {
                if !named.contains(&concept) {
                    named.push(concept);
                }
            }
            said.push(wording);
        }
        Some(said)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listener_and_turn_share_the_same_vocabulary_and_source() {
        let adapter = English::without_settings();
        let context = Context::default();
        let mut listener = LanguageContext::everything();
        let line = "Do you have bread?";
        let full = adapter.read_listener(line, &context, &listener);
        assert_eq!(full.0, adapter.read_turn(line, &context));
        listener.knows.clear();
        let limited = adapter.read_listener(line, &context, &listener);
        assert_eq!(limited.1, Engine.analyze(line, &listener));
        assert_eq!(limited.0, English::new(&listener).read_turn(line, &context));
        assert_ne!(limited.1, full.1);
    }

    struct Alternate;

    fn greeting() -> Message {
        Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap()
    }

    impl LanguagePort for Alternate {
        fn read(&self, text: &str, _: &Context) -> Readings {
            if text == "Friend, hail." {
                Readings {
                    candidates: vec![Candidate { source: 0..text.len(), meaning: greeting(), confidence: 100 }],
                    gaps: Vec::new(),
                }
            } else {
                Readings { candidates: Vec::new(), gaps: vec![Gap::Unsupported(0..text.len())] }
            }
        }

        fn word(&self, message: &Message, _: &Context, _: Manner) -> Option<Wording> {
            (message == &greeting()).then(|| Wording { text: "Friend, hail.".into(), lost: Vec::new() })
        }
    }

    #[test]
    fn two_adapters_expose_the_same_greeting_without_sharing_syntax() {
        let settings = LanguageContext::everything();
        let english = English::new(&settings);
        let context = Context::default();
        for (port, line) in [(&english as &dyn LanguagePort, "Hello."), (&Alternate, "Friend, hail.")] {
            let result = port.read(line, &context);
            assert!(result.gaps.is_empty(), "{result:?}");
            let candidate = &result.candidates[0];
            assert_eq!(candidate.meaning, greeting());
            assert_eq!(line.get(candidate.source.clone()), Some(line));
            let said = port.word(&candidate.meaning, &context, super::super::manner::WHOLE).unwrap();
            assert!(said.lost.is_empty(), "{said:?}");
            assert_eq!(port.read(&said.text, &context).candidates[0].meaning, candidate.meaning);
        }
    }

    #[test]
    fn graph_participants_survive_wording_or_defer_the_line() {
        let mut settings = LanguageContext::everything();
        settings.says = super::super::Concept::every();
        settings.says.sort();
        let english = English::new(&settings);
        let context = Context::default();
        for (event, object, kind, role, phrase, named_phrase) in [
            ("Buy", "theme", "Bread", "beneficiary", "for you", "for john"),
            ("Fight", "patient", "Wolf", "side", "on your side", "on the side of john"),
        ] {
            let line = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {event} agent:n1 {object}:n2 {role}:n3 | n1 En speaker | n2 En D {kind} | n3 En addressee");
            let message = Message::parse(&line).unwrap();
            let manner = super::super::manner::WHOLE;
            let said = english.word(&message, &context, manner).unwrap_or_else(|| panic!("no wording for {event}"));
            assert!(said.text.to_lowercase().contains(phrase), "{said:?}");
            assert!(said.lost.is_empty());
            let named = Message::parse(&line.replace("n3 En addressee", "n3 En name:0 | names John")).unwrap();
            let said = english.word(&named, &context, manner).unwrap();
            assert!(said.text.to_lowercase().contains(named_phrase), "{said:?}");
            let missing = Message::parse(&line.replace("n3 En addressee", "n3 En unknown")).unwrap();
            assert!(english.word(&missing, &context, manner).is_none());
            assert!(english.word(&message, &context, Manner { cut_off: true, ..manner }).is_none());
        }
    }

    #[test]
    fn the_neutral_port_preserves_age_and_honours_brevity() {
        let context = Context::default();
        let settings = LanguageContext::everything();
        let english = English::new(&settings);
        let plan = super::super::speech::age_plan(47, true, Register::Plain);
        let (meaning, brevity) = super::super::speech::age_wording_request(&plan).unwrap();
        let long = super::super::manner::WHOLE;
        let brief = Manner { brevity, ..long };
        assert_eq!(english.word(&meaning, &context, brief).unwrap().text, "I am 47.");
        assert_eq!(english.word(&meaning, &context, long).unwrap().text, "I am 47 years old.");
    }

    #[test]
    fn a_named_availability_graph_keeps_the_polar_question() {
        let context = Context::default();
        let language = English::without_settings();
        let availability = language.read_direct("Do you have bread?", &context);
        let quantity = language.read_direct("How many hammers do you have?", &context);
        assert_eq!(availability.candidates.len(), 1);
        assert_eq!(quantity.candidates.len(), 1);
        assert_eq!(availability.candidates[0].meaning.act, crate::mcl::Act::AskIf);
        assert_eq!(quantity.candidates[0].meaning.act, crate::mcl::Act::AskWh);
        assert_eq!(availability.candidates[0].source, 0..18);
    }

    #[test]
    fn recognising_a_ware_does_not_decide_whether_to_deny_stock() {
        let line = "Do you have cheese?";
        let stock = Clarification::Word { start: 12, end: 18, class_only: false };
        let language = English::without_settings();
        assert!(language.unmodelled_goods(line, stock));
        let question = language.clarify(line, stock, ClarificationStyle::NameGap { variant: 0 }).unwrap();
        assert!(question.asks);
        let denial = language.clarify(line, stock, ClarificationStyle::NoStock).unwrap();
        assert!(!denial.asks);
        assert_eq!(denial.text, "I don't have cheese.");
    }
}
