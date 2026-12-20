//! Resolve a player's turn once, in the listener's context before learning it.
use super::*;
use lingua::english::{dialogue::{self, Form, Goods, Kin, Notice, Payment, Personal, Route}, moves, read, reference};
use reply::{Dialogue, Family, Known};

/// A location that the completed reply licenses a follow-up to ask about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LocationTopic {
    OwnWork(kernel::PlaceId),
}

impl LocationTopic {
    pub(super) fn delivered(message: &lingua::mcl::Message, person: &world::Person, at: GameTime) -> Option<Self> {
        use lingua::mcl::{legend, Act, Aspect, Ent, Modality, Node, Role, Tense};
        let Node::Ev { concept, roles, attrs } = message.nodes.first()? else { return None };
        let role = |want| message.nodes.get(usize::from(roles.iter().find(|(role, _)| *role == want)?.1.0));
        if message.act != Act::Assert || attrs.negative || attrs.aspect != Some(Aspect::Ongoing)
            || attrs.tense.is_some_and(|(tense, _)| tense != Tense::Now)
            || attrs.modality != Modality::None || legend::name_of(*concept) != "Go"
            || role(Role::Agent) != Some(&Node::En(Ent::Speaker)) {
            return None;
        }
        let goal = match role(Role::Goal) {
            None | Some(Node::En(Ent::Unknown)) => role(Role::Place),
            goal => goal,
        };
        let Node::En(Ent::Desc { concept, .. }) = goal? else { return None };
        if legend::name_of(*concept) != "Work" || person.routine.is_empty() {
            return None;
        }
        let minute = (at.hour() * 60 + at.minute()) as u16;
        let slot = person.slot_at(minute);
        (slot.activity == world::Activity::Work && slot.place == person.work).then_some(Self::OwnWork(slot.place))
    }

    pub(super) fn place(self) -> kernel::PlaceId {
        match self { Self::OwnWork(place) => place }
    }
}

/// What the player can point back to in the next turn. Never filled by a
/// planned, cancelled, overheard or inaudible reply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Anchor {
    #[default]
    None,
    Price { stack: u32, qty: u32, coins: u32 },
    Loan { item: Concept, ground: reply::LoanGround },
    Buyer { item: Concept, qty: Option<u32>, interested: bool },
    NoStock { item: Concept, lied: bool },
    NoWares,
    News,
    Place { destination: Concept, query: Route, id: Option<u32> },
    Work(dialogue::Work, Option<u32>),
    Address(Concept),
    Family(Concept),
    AbsentKin(Concept),
    Correction(dialogue::Detail),
    Dispute,
    Referral(Concept),
    /// The resident asked what is offered to it. No goods are in focus.
    Offering,
    Words,
}

/// Who can challenge what the speaker actually said. Keeping this trace
/// cannot revive a referent or a price from a previous exchange.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Claim {
    pub proposition: Option<Box<lingua::mcl::Message>>,
    pub by: PersonId,
    pub to: PersonId,
    pub question: Option<u64>,
    pub lied: bool,
    pub interrupted: bool,
    pub reminded: bool,
}

impl Claim {
    pub(super) fn shared(&self, by: PersonId, to: PersonId) -> bool {
        self.by == by && self.to == to
    }

    pub(super) fn after(self, turn: Dialogue, recalled: Option<u64>, disputing: bool) -> Option<Self> {
        match turn {
            Dialogue::Challenge { lied: Some(_), .. } => Some(self),
            Dialogue::Rephrase | Dialogue::All { claims: Some(true) } if disputing => Some(self),
            Dialogue::Referral { matched: false, .. } if !self.interrupted =>
                Some(Self { interrupted: true, ..self }),
            _ if recalled.is_some() && self.question == recalled && !self.reminded => Some(Self { reminded: true, ..self }),
            _ => None,
        }
    }
}

impl Anchor {
    fn site(self) -> Option<Concept> {
        match self {
            Self::Place { destination, .. } => Some(destination),
            Self::Work(work, _) => work.site(),
            Self::Address(Concept::Work) => Some(Concept::Work),
            _ => None,
        }
    }

    fn site_id(self) -> Option<u32> {
        match self {
            Self::Place { id, .. } | Self::Work(_, id) => id,
            _ => None,
        }
    }

    pub(super) fn delivered(previous: Self, dialogue: Dialogue, plan: &SpeechPlan, lied: bool, loan: Option<reply::LoanGround>) -> Self {
        match dialogue {
            Dialogue::CheckWord(d) if plan.utt.act == Act::Clarify => return Self::Correction(d),
            // Confirming the size of an existing lot does not issue a price.
            // The speaker and recipient were checked again in reply::conversation.
            Dialogue::QuoteSize { offer, .. } if plan.utt.act == Act::Assert => {
                let expected = Self::Price { stack: offer.thing.0, qty: u32::from(offer.qty), coins: offer.coins };
                return if previous == expected && plan.utt.content.as_ref().is_some_and(|c|
                    c.pred == Concept::Cost && !c.neg && c.qty == Some(u32::from(offer.qty)) && c.coins == Some(offer.coins)
                ) { previous } else { Self::None };
            }
            Dialogue::Route { destination, query } if plan.utt.act == Act::Assert => {
                let id = plan.utt.content.as_ref().and_then(|c| c.frame.as_ref())
                    .and_then(|frame| frame.message.as_ref()).and_then(|m| m.nodes.iter().find_map(|node| match node {
                        lingua::mcl::Node::En(lingua::mcl::Ent::Place(id)) => Some(*id),
                        _ => None,
                    }));
                return Self::Place { destination, query, id };
            }
            Dialogue::Site { id, kind, query } if plan.utt.act == Act::Assert =>
                return Self::Place { destination: kind, query, id: Some(id) },
            Dialogue::Work(query, site) if plan.utt.act == Act::Assert && query.site().is_some() =>
                return Self::Work(query, site),
            Dialogue::Residence(_) if plan.utt.act == Act::Assert && plan.utt.content.is_some() =>
                return Self::Address(Concept::Home),
            Dialogue::Kin(Kin::Housemates, _) => return Self::None,
            Dialogue::Kin(_, subject) if plan.utt.act == Act::Assert => {
                if plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Have && c.neg) {
                    return Self::AbsentKin(subject);
                }
                return Self::Family(subject);
            }
            Dialogue::Challenge { .. } => return Self::Dispute,
            Dialogue::Notice(Notice::News | Notice::More | Notice::Today) if plan.utt.act == Act::Assert => return Self::News,
            Dialogue::Rephrase | Dialogue::All { claims: Some(true) } if previous == Self::Dispute => return previous,
            Dialogue::Referral { matched: false, .. } => return Self::None,
            Dialogue::WaresReason => return Self::None,
            Dialogue::Rephrase | Dialogue::All { .. } | Dialogue::UnresolvedRecall => return Self::None,
            Dialogue::Payment(Payment::Repay) if matches!(previous, Self::Loan { .. }) => return previous,
            _ => {}
        }
        if let Some(c) = &plan.utt.content {
            if !lied && plan.utt.act == Act::Assert && !c.neg && c.agent == Arg::Speaker && matches!(c.place, Arg::Name(_)) {
                if c.pred == Concept::WorkV { return Self::Address(Concept::Work); }
                if c.pred == Concept::Live { return Self::Address(Concept::Home); }
            }
            if let Some(ground) = loan.filter(|_| plan.utt.act == Act::Refuse && c.pred == Concept::Lend) {
                if c.coins.is_some() { return Self::Loan { item: Concept::Coin, ground }; }
                if let Arg::Thing { concept: item, .. } = c.thing { return Self::Loan { item, ground }; }
            }
            if !lied && plan.utt.act == Act::Assert && c.pred == Concept::Sell && c.neg && c.agent == Arg::Speaker && c.place == Arg::None
                && matches!(c.thing, Arg::Thing { concept: Concept::Thing, referent: None, .. }) {
                return Self::NoWares;
            }
            if plan.utt.act == Act::Assert && c.pred == Concept::Have && c.neg && c.agent == Arg::Speaker {
                if let Arg::Thing { concept, .. } = c.thing {
                    if reply::kind_of(concept).is_some() { return Self::NoStock { item: concept, lied }; }
                }
            }
            if matches!(plan.utt.act, Act::Assert | Act::Offer) && c.pred == Concept::Buy && c.agent == Arg::Speaker {
                match c.thing {
                    // "I'm not looking to buy anything": no goods are in focus.
                    Arg::Thing { concept: Concept::Thing, .. } => return Self::None,
                    Arg::Thing { concept: item, .. } => return Self::Buyer { item, qty: c.qty, interested: !c.neg },
                    _ => {}
                }
            }
            // "I want to buy flour": the goods are the patient of the wish.
            if plan.utt.act == Act::Assert && c.pred == Concept::Want && c.agent == Arg::Speaker && !c.neg
                && matches!(c.thing, Arg::Thing { concept: Concept::Buy, .. }) {
                if let Arg::Thing { concept: item, .. } = c.patient {
                    return Self::Buyer { item, qty: c.qty, interested: true };
                }
            }
            if matches!(plan.utt.act, Act::AskWh(_)) && c.pred == Concept::Sell && c.agent == Arg::Addressee && c.thing == Arg::Asked {
                return Self::Offering;
            }
            if plan.utt.act == Act::Assert && c.pred == Concept::Cost && !c.neg {
                if let (Arg::Thing { referent: Some(stack), .. }, Some(coins)) = (&c.thing, c.coins) {
                    return Self::Price { stack: *stack, qty: c.qty.unwrap_or(1), coins };
                }
            }
            if plan.utt.act == Act::Request && c.pred == Concept::Ask {
                if let Arg::Thing { concept, .. } = c.patient {
                    return Self::Referral(concept);
                }
            }
        }
        match plan.utt.act {
            Act::Clarify if dialogue == Dialogue::Ordinary => Self::Words,
            _ => Self::None,
        }
    }
}

/// Carried as far as delivery. A later change of focus cannot rebind the
/// original question or turn a fragment into an instruction.
#[derive(Default)]
pub(super) struct Reading {
    pub before: Before,
    pub graph: Option<String>,
    pub reader: Option<&'static str>,
    pub dialogue: Dialogue,
    /// A complete question can be deferred even after the speaker has
    /// left. Do not recover a fragment from the last conversation.
    pub independent: bool,
    pub gap: Option<Trouble>,
    pub completed: Option<String>,
    pub level: Option<u8>,
}

/// Keep the final issue in the normal focus position. Any earlier
/// question retains its own binding from before this turn was heard.
#[derive(Clone, Copy)]
#[repr(u8)]
pub(super) enum Binding { Quote, Lender, Destination, Job, Farewell, Introduction, Gift }

impl Binding {
    pub(super) fn permits(self, deed: &Deed, sale: Option<(ThingId, u16, u32)>) -> bool {
        match (self, deed) {
            (Self::Quote, Deed::Sell { thing, qty, coins }) => sale == Some((*thing, *qty, *coins)),
            (Self::Lender, Deed::Lend { .. }) | (Self::Destination, Deed::Promise { .. })
            | (Self::Job, Deed::TakeUp { .. }) | (Self::Farewell, Deed::Leave)
            | (Self::Introduction, Deed::Named) | (Self::Gift, Deed::TakeMeat) => true,
            _ => false,
        }
    }
}

pub(super) fn binding(graph: &lingua::plan::TurnReadings, a: &Analysis, dialogue: &Dialogue, text: &str) -> Option<Binding> {
    use lingua::mcl::{Act as M, Node, Role};
    use lingua::plan::turn::{Open, Scope};
    use lingua::plan::Gap;
    let utt = &a.readings.first()?.utt;
    if utt.act == Act::Farewell { return Some(Binding::Farewell); }
    if graph.truncated || a.ambiguous_ref || a.unsupported.is_some() { return None; }
    // The full dialogue construction has resolved a count, plural or counteroffer
    // against one delivered quote. The isolated sentence reader lacks that lot.
    if matches!(dialogue, Dialogue::Take(_)) || utt.act == Act::Propose {
        let c = utt.content.as_ref()?;
        if c.neg || c.link.is_some() || c.agent != Arg::Speaker { return None; }
        let form = dialogue::construction(text);
        let plural = matches!(form, Some(Form::Goods { action: Goods::Take { .. }, .. }));
        let resolved = match (utt.act, c.pred, form) {
            (Act::Propose, Concept::Pay, Some(Form::Counter(n) | Form::Goods { action: Goods::ReviseSum, count: Some(n), .. })) =>
                c.coins == Some(n) && n > 0,
            (Act::Promise, Concept::Take, Some(Form::TakeSingle | Form::TakeCount(_) | Form::Goods { action: Goods::Take { .. }, .. })) =>
                matches!(dialogue, Dialogue::Take(_)),
            _ => false,
        };
        if resolved && graph.turns.len() <= 1
            && graph.gaps.iter().all(|g| match g {
                Gap::Conversion(_) => graph.turns.is_empty(),
                Gap::Missing(Role::Theme) => plural || graph.turns.is_empty(),
                Gap::Unknown(_) => plural,
                _ => false,
            })
            && graph.turns.iter().all(|t| matches!(t.moves.as_slice(), [m] if m.proposes()
                && m.meaning.validate().is_ok() && m.slots.iter().all(|s| s.event.0 == 0 && s.role == Role::Theme
                    && (s.open == Open::Anaphor || plural && matches!(s.open, Open::Unknown | Open::Missing))))) {
            return Some(Binding::Quote);
        }
    }
    let turn = graph.only()?;
    if turn.moves.iter().all(|m| m.scope == Scope::Direct && matches!(m.meaning.act, M::Thank | M::Farewell))
        && turn.moves.iter().any(|m| m.meaning.act == M::Farewell) { return Some(Binding::Farewell); }
    let [mv] = turn.moves.as_slice() else { return None };
    if mv.scope != Scope::Direct || mv.meaning.validate().is_err() { return None; }
    let Node::Ev { concept, attrs, .. } = mv.meaning.nodes.first()? else { return None };
    if attrs.negative { return None; }
    let name = lingua::mcl::legend::name_of(*concept);
    let c = utt.content.as_ref()?;
    if c.neg || c.link.is_some() { return None; }
    let slot = |role, open| matches!(mv.slots.as_slice(), [s] if s.event.0 == 0 && s.role == role && s.open == open);
    match (mv.meaning.act, name, utt.act, c.pred) {
        (M::Promise, "Take", Act::Promise, Concept::Take) if slot(Role::Theme, Open::Anaphor) && c.agent == Arg::Speaker => Some(Binding::Quote),
        (M::Request, "Borrow", Act::Request, Concept::Borrow) if slot(Role::Source, Open::Missing) && c.agent == Arg::Speaker => Some(Binding::Lender),
        (M::Promise, "Bring", Act::Promise, Concept::Bring) if slot(Role::Goal, Open::Missing) && c.agent == Arg::Speaker => Some(Binding::Destination),
        (M::Offer, "Do", Act::Offer, Concept::Do) if slot(Role::Theme, Open::Anaphor) && c.agent == Arg::Speaker => Some(Binding::Job),
        (M::Assert, "Be", Act::Assert, Concept::Be) if mv.slots.is_empty() => Some(Binding::Introduction),
        (M::Assert, "Have", Act::Assert, Concept::Have) if mv.slots.is_empty() && crate::answers::takeup::meat_gift(utt.act, c) => Some(Binding::Gift),
        _ => None,
    }
}

#[derive(Default)]
pub(super) struct Before {
    pub binding: Option<Binding>,
    pub sale: Option<(ThingId, u16, u32)>,
    pub greet: bool,
    /// The visitor turned down how the last line was taken, and says again what was meant.
    pub denies: bool,
    pub information_only: bool,
    pub question: Option<Box<(Analysis, Dialogue)>>,
    pub extra_questions: Vec<(Analysis, Dialogue)>,
    pub composition: Option<String>,
    pub spans: Vec<(usize, usize)>,
    attention: u8,
}

impl Before {
    /// What a pending reply keeps of this reading. A line not understood keeps nothing of what it would have bound
    /// (a quote, a sale, a question, a composition) but the ban on deeds: `information_only` is set exactly for a
    /// blurred or unclear line of a visitor, and dropping it at the reply would let that line reach a deed (card D02).
    pub(super) fn for_delivery(self, understood: bool) -> Before {
        if understood {
            return self;
        }
        let mut kept = Before::default();
        kept.information_only = self.information_only;
        kept
    }
}

pub(super) struct Choice {
    pub analysis: Analysis,
    pub reading: Reading,
    pub trace: Option<String>,
}

/// An explicit indefinite purchase inquiry needs no lot from the previous turn.
pub(super) fn purchase_inquiry(read: &lingua::plan::TurnReadings, text: &str, profile: Profile) -> Option<Choice> {
    use lingua::mcl::{Act as MAct, Ent, Node, Op, Role};
    let turn = read.only()?;
    let [mv] = turn.moves.as_slice() else { return None };
    let m = &mv.meaning;
    if mv.scope != lingua::plan::turn::Scope::Direct || turn.confidence < 50
        || mv.source != (text.len() - text.trim_start().len()..text.trim_end().len())
        || m.act != MAct::AskIf || m.validate().is_err() || !profile.reads(m) {
        return None;
    }
    let Node::Op { op: Op::Wants, args } = m.nodes.first()? else { return None };
    let [_, event] = args.as_slice() else { return None };
    if !mv.slots.iter().all(|s| s.event == *event && s.role == Role::Theme && s.open == lingua::plan::turn::Open::Indefinite) {
        return None;
    }
    let Node::Ev { roles, .. } = m.nodes.get(usize::from(event.0))? else { return None };
    if roles.len() != 2 || !roles.iter().any(|(role, id)| *role == Role::Agent
        && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee))) { return None; }
    let (_, theme) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
    let Node::En(Ent::Desc { concept, given: false, count: None, qualities, of: None }) = m.nodes.get(usize::from(theme.0))? else { return None };
    if !qualities.is_empty() || lingua::mcl::legend::name_of(*concept) != "Thing"
        || crate::answers::buying::asked(m, false) != Some(crate::answers::buying::Offered::Unsaid) { return None; }
    let plan = lingua::english::speech::plan_of_message(m, lingua::english::Register::Plain)?;
    let analysis = Analysis::from_reading(lingua::english::Reading { utt: plan.utt, certainty: plan.certainty, confidence: turn.confidence });
    Some(Choice { analysis, reading: Reading { reader: Some("turn"), dialogue: Dialogue::AskedToBuy,
        before: Before { information_only: true, ..Before::default() }, ..Reading::default() }, trace: None })
}

pub(super) fn readable(a: &Analysis, profile: Profile) -> bool {
    a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref())
        .and_then(|f| f.message.as_deref()).is_none_or(|m| profile.reads(m))
}

/// Whether a bare noun can name what somebody sells: a thing, a material or an animal, also one the town has no
/// stock of. A place or a person said alone is no answer to "What are you offering?".
fn goods_word(item: Concept) -> bool {
    use lingua::mcl::legend::{self, Class};
    matches!(legend::entry(item.mcl()).class, Class::Thing | Class::Material | Class::Animal)
}

pub(super) fn message(a: &Analysis) -> Option<lingua::mcl::Message> {
    a.readings.first().map(|r| lingua::english::speech::heard(r).0)
}

fn same_answer_issue(a: &Choice, b: &Choice) -> bool {
    let meaning = |choice: &Choice| {
        let reading = choice.analysis.readings.first()?;
        let (meaning, lost) = lingua::english::speech::heard(reading);
        (lost.0.is_empty() && matches!(meaning.act, lingua::mcl::Act::AskIf | lingua::mcl::Act::AskWh))
            .then(|| meaning.canonical())
    };
    a.reading.dialogue == b.reading.dialogue && meaning(a).is_some_and(|first| Some(first) == meaning(b))
}

fn question_meaning(analysis: &Analysis) -> Option<(lingua::mcl::Message, Option<lingua::english::Utterance>)> {
    let reading = analysis.readings.first()?;
    let (meaning, lost) = lingua::english::speech::heard(reading);
    Some((meaning.canonical(), (!lost.0.is_empty()).then(|| reading.utt.clone())))
}

fn same_questions(a: &Choice, b: &Choice) -> bool {
    let meaning = |choice: &Choice| {
        let earlier = choice.reading.before.question.as_deref().map(|(analysis, dialogue)| {
            (question_meaning(analysis), *dialogue)
        });
        (question_meaning(&choice.analysis), choice.reading.dialogue, earlier,
            choice.reading.before.extra_questions.iter().map(|(analysis, dialogue)| (question_meaning(analysis), *dialogue)).collect::<Vec<_>>(),
            choice.reading.before.greet, choice.reading.before.information_only)
    };
    meaning(a) == meaning(b)
}

fn select_questions(mut choices: Vec<Choice>) -> Option<Choice> {
    // Comparable alternatives require a clear lead after the grammar has ranked them.
    const ATTENTION_MARGIN: u8 = 8;
    let level = |choice: &Choice| choice.reading.before.attention;
    choices.sort_by_key(|choice| std::cmp::Reverse(level(choice)));
    let mut choices = choices.into_iter();
    let first = choices.next()?;
    let tied = choices.take_while(|choice| level(&first) - level(choice) < ATTENTION_MARGIN)
        .any(|choice| !same_questions(&first, &choice));
    (!tied).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(dialogue: Dialogue, attention: u8) -> Choice {
        Choice {
            analysis: moves::fragment(),
            reading: Reading { dialogue, before: Before { attention, ..Before::default() }, ..Reading::default() },
            trace: None,
        }
    }

    #[test]
    fn competing_constructions_need_a_clear_lead_to_change_the_meaning() {
        let ordinary = Dialogue::Ordinary;
        let other = Dialogue::WhichQuestion;
        assert!(select_questions(vec![choice(ordinary, 50), choice(other, 50)]).is_none());
        assert!(select_questions(vec![choice(ordinary, 50), choice(other, 43)]).is_none());
        assert!(select_questions(vec![choice(ordinary, 50), choice(ordinary, 50)]).is_some());
        let selected = select_questions(vec![choice(ordinary, 42), choice(other, 50)]).unwrap();
        assert_eq!(selected.reading.dialogue, other);
    }

    #[test]
    fn attention_selects_the_place_bound_within_each_candidate() {
        let line = "Where is the inn and is it open?";
        let turn = lingua::english::composition::parse(line).unwrap();
        let [first, second] = turn.questions.as_slice() else { panic!("expected a question pair"); };
        let route = |destination| Dialogue::Route { destination, query: Route::Location };
        let hours = |place| dialogue::Work::Hours { place: Some(place), when: dialogue::Hours::Now };
        let response = |analysis, dialogue, level| Choice {
            analysis,
            reading: Reading { dialogue, level: Some(level), ..Reading::default() },
            trace: Some(String::new()),
        };
        super::super::tests::with_counter_ground(|chat, listener, ground| {
            let bind = |destination, attention| chat.bind_questions(&turn, listener, Profile::default(), ground, |question, site| {
                if question.span == first.span {
                    assert!(site.is_none());
                    return Some(response(moves::route(Route::Location, destination), route(destination), attention));
                }
                assert_eq!(question.span, second.span);
                let query = hours(site.and_then(Anchor::site).expect("first child's site"));
                Some(response(moves::work(query), Dialogue::Work(query, None), 96))
            }).unwrap();
            let select = |inn, shrine| select_questions(vec![bind(Concept::Inn, inn), bind(Concept::Shrine, shrine)]);
            for (inn, shrine, place) in [(96, 72, Concept::Inn), (72, 96, Concept::Shrine)] {
                let winner = select(inn, shrine).unwrap();
                assert_eq!(winner.reading.dialogue, Dialogue::Work(hours(place), None));
                assert_eq!(winner.reading.before.question.as_deref().map(|(_, dialogue)| *dialogue), Some(route(place)));
                assert_eq!(winner.reading.before.spans, [first.span, second.span]);
            }
            assert!(select(96, 89).is_none());
        });
    }

    #[test]
    fn question_choice_compares_roles_even_when_graph_node_numbers_differ() {
        let q = |text| {
            let frame = lingua::mcl::Message::parse(text).unwrap();
            let mut analysis = Engine.analyze("Do you have bread?", &LanguageContext::everything());
            let frame = lingua::english::Frame {
                tense: None, aspect: None, modality: lingua::mcl::Modality::None,
                act: None, message: Some(Box::new(frame)),
            };
            analysis.readings[0].utt.content.as_mut().unwrap().frame = Some(frame.clone());
            analysis.sentences[0].utt.content.as_mut().unwrap().frame = Some(frame);
            Choice { analysis, ..choice(Dialogue::Ordinary, 100) }
        };
        let left = q("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread");
        let right = q("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n2 theme:n1 | n1 En D Bread | n2 En addressee");
        let different = q("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n2 theme:n1 | n1 En D Grain | n2 En addressee");
        assert!(same_questions(&left, &right));
        assert!(!same_questions(&left, &different));
        assert!(select_questions(vec![left, right]).is_some());
    }

    #[test]
    fn unresolved_roles_do_not_merge_when_the_projection_loses_them() {
        let with_pronoun = |pronoun| {
            let mut analysis = Engine.analyze("Do you have bread?", &LanguageContext::everything());
            for reading in analysis.readings.iter_mut().chain(analysis.sentences.iter_mut()) {
                let content = reading.utt.content.as_mut().unwrap();
                content.frame = None;
                content.thing = lingua::english::Arg::Third(pronoun);
            }
            Choice { analysis, ..choice(Dialogue::Ordinary, 100) }
        };
        let first = with_pronoun(0);
        let second = with_pronoun(1);
        assert_eq!(message(&first.analysis), message(&second.analysis));
        assert!(!same_questions(&first, &second));
        assert!(select_questions(vec![first, second]).is_none());
    }
    #[test]
    fn question_identity_ignores_paraphrasing_and_keeps_time_and_participants() {
        let context = LanguageContext::everything();
        let question = |line: &str| Choice {
            analysis: Engine.analyze(line, &context),
            ..choice(Dialogue::Ordinary, 100)
        };
        let age = question("How old are you?");
        assert!(same_answer_issue(&age, &question("How old are you")));
        assert!(!same_answer_issue(&age, &question("How old am I?")));
        let today = question("Did I ask you this morning about bread?");
        let same = Choice {
            analysis: read::implicit_recall("Did I ask this morning about bread?", &context).unwrap(),
            ..choice(Dialogue::Ordinary, 100)
        };
        let yesterday = question("Did I ask you about bread yesterday?");
        assert!(same_answer_issue(&today, &same));
        assert!(same_answer_issue(&yesterday, &yesterday));
        assert!(!same_answer_issue(&today, &yesterday));
    }
}

/// A tenuous reference can be lost even if each word was easy to hear.
/// This threshold applies only to binding context, never to explicit roles.
const TRACK_REFERENCE: u8 = 15;

pub(super) fn follow_topic(a: &Analysis, reminder: bool) -> Option<(Concept, lingua::mcl::Message)> {
    let [r] = a.sentences.as_slice() else { return None };
    let c = r.utt.content.as_ref()?;
    if r.utt.act != Act::AskIf || !matches!(c.thing, Arg::Thing { .. }) { return None; }
    match c.pred {
        Concept::Ask if reminder => {}
        Concept::Have if !reminder && c.agent == Arg::Addressee && c.qty.is_none() && !c.neg => {}
        _ => return None,
    }
    Some((c.pred, message(a)?))
}

fn substitute(c: &Conv, item: Concept) -> Option<Analysis> {
    let topic = lingua::mcl::Ent::Desc {
        concept: item.mcl(), count: None, qualities: Vec::new(), given: false, of: None,
    };
    let (pred, message) = c.follow_topic.as_ref()?;
    moves::follow_question(Context::complete_message(message, &topic, true)?, *pred, item)
}

/// Bind only what the construction left open. A mention can support a question,
/// but taking goods requires a unique, delivered price between these people.
struct ExchangeView<'a> {
    current: Option<&'a Conv>,
    cx: &'a LanguageContext,
    listener: PersonId,
    speaker: PersonId,
    g: &'a Ground<'a>,
}

impl ExchangeView<'_> {
    fn offer(&self) -> Option<(Quote, Concept)> {
        let c = self.current?;
        let q = c.quote?;
        let Anchor::Price { stack, qty, coins, .. } = c.anchor else { return None };
        if q.me != self.listener || q.asker != self.speaker || q.thing.0 != stack
            || u32::from(q.qty) != qty || q.coins != coins || !c.open.contains(&q) {
            return None;
        }
        let kind = self.g.living?.things.get(q.thing)?.kind;
        Some((q, reply::concept_of(kind)?))
    }

    fn subject(&self) -> Option<Concept> {
        if matches!(self.current?.anchor, Anchor::Place { .. } | Anchor::Work(..) | Anchor::Address(_) | Anchor::Family(_) | Anchor::AbsentKin(_)
            | Anchor::Referral(_) | Anchor::Correction(_) | Anchor::News | Anchor::NoWares | Anchor::Offering) { return None; }
        if let Some((_, item)) = self.offer() { return Some(item); }
        if let Anchor::NoStock { item, .. } | Anchor::Buyer { item, .. } = self.current?.anchor { return Some(item); }
        // A refusal is itself a mention. Its object, or that of the
        // immediately preceding question, can still be in focus.
        let first = self.cx.mentions.iter().find(|m| !matches!(m.kind, reference::Kind::Refusal | reference::Kind::Price))?;
        (first.kind == reference::Kind::Thing && reply::kind_of(first.concept).is_some()).then_some(first.concept)
    }

    fn focused(&self) -> Option<(Quote, Concept)> {
        let pair = self.offer()?;
        (self.current?.open.len() == 1).then_some(pair)
    }

    fn named(&self, item: Concept, count: Option<u32>) -> (Analysis, Dialogue) {
        let kind = reply::kind_of(item);
        let stack = |q: &Quote| q.me == self.listener && q.asker == self.speaker && kind.is_some()
            && self.g.living.and_then(|l| l.things.get(q.thing)).map(|t| t.kind) == kind;
        let mut matching = self.current.into_iter().flat_map(|c| &c.open).copied().filter(stack);
        let offer = matching.next();
        if matching.next().is_some() { return (moves::fragment(), Dialogue::WhichItem); }
        let action = Goods::Take { pair: false };
        let a = moves::goods(action, item, count, offer.map(|q| q.thing.0));
        (a, offer.map_or(Dialogue::Unquoted, Dialogue::Select))
    }

    fn bind(&self, action: Goods, item: Option<Concept>, count: Option<u32>) -> Option<(Analysis, Dialogue)> {
        let anchor = self.current.map_or(Anchor::None, |c| c.anchor);
        let ordinary = |item| Some((moves::goods(action, item, count, None), Dialogue::Ordinary));
        match action {
            Goods::Take { pair } => {
                let (q, item) = self.focused()?;
                if q.qty < 2 || (pair && q.qty != 2) { return None; }
                let a = moves::goods(action, item, Some(u32::from(q.qty)), Some(q.thing.0));
                Some((a, Dialogue::Take(q)))
            }
            Goods::CheckQuantity => {
                let (offer, offered) = self.offer()?;
                if Some(offered) != item { return None; }
                let requested = count?;
                Some((moves::check_lot(offered, requested, offer.coins), Dialogue::QuoteSize { offer, requested }))
            }
            Goods::ReviseSum if matches!(anchor, Anchor::Loan { item: Concept::Coin, .. }) => ordinary(Concept::Coin),
            Goods::ReviseSum if matches!(anchor, Anchor::Price { .. }) =>
                Some((moves::counter(count?), Dialogue::Take(self.focused()?.0))),
            Goods::ReviseSum => None,
            Goods::ShortLoan => {
                let Anchor::Loan { item, .. } = anchor else { return None };
                (item != Concept::Coin).then(|| ordinary(item)).flatten()
            }
            Goods::BidAmount => {
                let Anchor::Buyer { item, .. } = anchor else { return None };
                ordinary(item)
            }
            _ => ordinary(item.or_else(|| self.subject())?),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Direct,
    Competing,
    PastEvent,
    UnresolvedPastEvent,
    PastAskForAddressee,
    PrecedingTopic,
    AmbiguousFollowUp,
    Construction,
    UnresolvedSpeechEvent,
    OpenSlot,
    PredictedWord,
}

impl Source {
    fn label(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Competing => "competing turn meanings",
            Self::PastEvent => "past event",
            Self::UnresolvedPastEvent => "unresolved past event",
            Self::PastAskForAddressee => "past Ask, recipient from addressee",
            Self::PrecedingTopic => "topic of preceding question",
            Self::AmbiguousFollowUp => "ambiguous follow-up",
            Self::Construction => "construction",
            Self::UnresolvedSpeechEvent => "unresolved speech event",
            Self::OpenSlot => "open slot",
            Self::PredictedWord => "predicted word",
        }
    }
}

impl Chat {
    pub(super) fn interpret(
        &self, listener: PersonId, u: &Utter, text: &str, cx: &LanguageContext,
        graph: &lingua::plan::TurnReadings, base: Analysis, repair: Option<&Clarification>,
        addressed: bool, profile: Profile, g: &Ground, now: GameTime,
        player: bool, visitor: bool, attention: bool, blurred: bool,
    ) -> Choice {
        let mut choice = if player && self.organic.grammar && self.organic.intent && !blurred
            && (attention || repair.is_some()) {
            self.select_turn(listener, u, text, cx, graph, base, repair, addressed, profile, g, now)
        } else {
            let mut reading = Reading::default();
            let analysis = if let Some((line, a)) = repair.and_then(|q| graph::complete(&q.original, &q.trouble, text, cx)) {
                reading.completed = Some(line);
                a
            } else {
                if player && self.organic.grammar && !blurred {
                    reading.gap = graph::trouble(text, &base);
                }
                base
            };
            Choice { analysis, reading, trace: None }
        };
        let before = &mut choice.reading.before;
        if visitor && !before.information_only {
            if blurred {
                before.information_only = true;
            } else if graph.protects_deeds() {
                before.binding = binding(graph, &choice.analysis, &choice.reading.dialogue, text);
                before.information_only = before.binding.is_none();
            }
        }
        choice
    }

    fn select_turn(&self, listener: PersonId, u: &Utter, text: &str, cx: &LanguageContext, graph: &lingua::plan::TurnReadings, base: Analysis,
        question: Option<&Clarification>, addressed: bool, profile: Profile, g: &Ground, now: GameTime) -> Choice {
        if question.is_none() {
            if let Some(choice) = purchase_inquiry(graph, text, profile) { return choice; }
        }
        if let Some(analysis) = lingua::english::speech::truth_question(graph, text) {
            let dialogue = if readable(&analysis, profile) && analysis.readings.iter().any(|r| r.utt.act == Act::AskIf) {
                Dialogue::Truth
            } else {
                Dialogue::Unclear
            };
            return Choice { analysis, reading: Reading { dialogue, reader: Some("turn"),
                before: Before { information_only: true, ..Before::default() }, ..Reading::default() }, trace: None };
        }
        let mut base = Some(base);
        let mut single = |line: &str, pending, site, projected, form: Option<&(String, Form)>| {
            self.interpret_one(listener, u, line, cx, pending, addressed, profile, g, now, site, projected, form, if line == text { base.take() } else { None })
        };
        if let Some(projected) = lingua::english::speech::direct_question(
            &*self.language, text, &lingua::mcl::Context::default(),
        ) {
            return single(text, question, None, Some(projected.analysis), projected.form.as_ref());
        }
        let turns = lingua::english::composition::parses(text);
        let Some(best) = turns.first() else {
            return single(text, question, None, None, None);
        };
        let unclear = || Choice {
            analysis: moves::fragment(),
            reading: Reading { dialogue: Dialogue::Unclear, reader: Some("composition"), ..Reading::default() },
            trace: self.lab.is_some().then(|| format!("unresolved {}", best.name())),
        };
        let preferred = || turns.iter().take_while(|turn| turn.rank() == best.rank());
        if preferred().any(lingua::english::composition::Turn::is_incomplete) { return unclear(); }
        let eligible = preferred()
            .filter_map(|turn| self.bind_questions(turn, listener, profile, g, |q, site| {
                let local_question = match (q.form.as_ref(), site.and_then(Anchor::site)) {
                    (Some((_, Form::SiteHours(when))), Some(place)) =>
                        Some(moves::work(dialogue::Work::Hours { place: Some(place), when: *when })),
                    (Some((_, Form::Route { query, destination: None })), Some(place))
                        if *query != Route::Continue => Some(moves::route(*query, place)),
                    _ => None,
                };
                let completion = q.completion(text)?;
                let surface = if local_question.is_some() { text.get(q.span.0..q.span.1)? } else { q.surface(text)? };
                let mut choice = single(surface, None, site, local_question.or_else(|| q.analysis()), q.form.as_ref());
                choice.reading.completed = Some(completion.to_owned());
                Some(choice)
            })).collect();
        select_questions(eligible).unwrap_or_else(unclear)
    }

    fn bind_questions(
        &self,
        turn: &lingua::english::composition::Turn,
        listener: PersonId,
        profile: Profile,
        g: &Ground,
        mut bind: impl FnMut(&lingua::english::composition::Question, Option<Anchor>) -> Option<Choice>,
    ) -> Option<Choice> {
        if let Some(name) = &turn.listener {
            if !g.name(listener).is_some_and(|s| s.eq_ignore_ascii_case(name)
                || s.split_whitespace().next().is_some_and(|n| n.eq_ignore_ascii_case(name))) {
                return None;
            }
        }
        let mut choices = Vec::new();
        let mut site = None;
        for q in &turn.questions {
            let part = bind(q, site)?;
            let a = &part.analysis;
            // An informational wrapper cannot promote an embedded offer,
            // declaration or acceptance to an independent instruction.
            if !readable(a, profile) || !a.unknown.is_empty() || !a.class_only.is_empty()
                || !a.missing.is_empty() || a.ambiguous_ref || a.unsupported.is_some() || a.seq.tie().is_some()
                || part.reading.gap.is_some() || part.reading.dialogue == Dialogue::Unclear
                || !matches!(a.sentences.as_slice(), [r] if r.confidence >= 50 &&
                    matches!(r.utt.act, Act::AskWh(_) | Act::AskIf | Act::Request)) {
                return None;
            }
            site = match part.reading.dialogue {
                Dialogue::Route { destination, query } => Some(Anchor::Place { destination, query, id: None }),
                Dialogue::Site { id, kind, query } => Some(Anchor::Place { destination: kind, query, id: Some(id) }),
                Dialogue::Work(work, id) if work.site().is_some() => Some(Anchor::Work(work, id)),
                _ => None,
            };
            choices.push(part);
        }
        let mut last = choices.pop()?;
        last.reading.before.attention = last.reading.level.unwrap_or(0);
        for first in &choices {
            last.reading.independent &= first.reading.independent;
            last.reading.before.attention = last.reading.before.attention.min(first.reading.level.unwrap_or(0));
        }
        choices.retain(|first| !same_answer_issue(first, &last));
        choices.dedup_by(|a, b| same_answer_issue(a, b));
        let mut earlier = choices.into_iter();
        let first = earlier.next();
        if let Some(trace) = &mut last.trace {
            last.reading.before.composition = Some(turn.name().to_owned());
            last.reading.before.spans = turn.questions.iter().map(|question| question.span).collect();
            let first = first.as_ref().and_then(|c| message(&c.analysis))
                .map_or_else(String::new, |m| format!(", earlier {}", m.spell()));
            *trace = format!("{}{first}, final {trace}", turn.name());
        }
        last.reading.before.greet = turn.greeting;
        last.reading.reader = Some("composition");
        last.reading.before.denies = turn.denies;
        last.reading.before.information_only = turn.questions.len() > 1 || turn.is_embedded();
        if let Some(first) = first {
            last.reading.before.question = Some(Box::new((first.analysis, first.reading.dialogue)));
        }
        last.reading.before.extra_questions = earlier.map(|c| (c.analysis, c.reading.dialogue)).collect();
        Some(last)
    }

    fn interpret_one(&self, listener: PersonId, u: &Utter, text: &str, cx: &LanguageContext,
        question: Option<&Clarification>, addressed: bool, profile: Profile, g: &Ground, now: GameTime, local_site: Option<Anchor>,
        projected: Option<Analysis>, projected_form: Option<&(String, Form)>, base: Option<Analysis>) -> Choice {
        let current = self.conv_of(listener, u.speaker).map(|i| &self.convs[i]).filter(|c| !c.closed);
        let preceding = current.map_or(Anchor::None, |c| c.anchor);
        let story = current.and_then(|c| c.story.as_ref());
        // What a short answer about goods goes back to: the last reply, or what was asked before an aside.
        let trading = current.and_then(|c| super::expect::Suspended::resumes(c.suspended, preceding, now)).unwrap_or(preceding);
        let native = projected.is_some();
        // A question of the families of events is read only where the older reader finds no clear meaning.
        let (base, reader) = if let Some(projected) = projected {
            (projected, "turn")
        } else {
            let older = base.unwrap_or_else(|| Engine.analyze(text, cx));
            let clear = older.readings.first().is_some_and(|r| r.confidence >= 50) && older.unknown.is_empty()
                && older.class_only.is_empty() && older.missing.is_empty() && older.unsupported.is_none();
            if let Some(family) = (!clear).then(|| lingua::english::speech::family_question(text)).flatten() {
                (family, "family")
            } else {
                (older, "legacy")
            }
        };
        let proposed = self.lab.is_some().then(|| message(&base).map_or_else(|| "-".into(), |m| m.spell()));
        let attention = |a: &Analysis| self.player_listening(listener, u, a, addressed, readable(a, profile), g, now);
        let mut reading = Reading::default();
        let mut source = Source::Direct;
        let mut analysis = base;
        let exchange = ExchangeView { current, cx, listener, speaker: u.speaker, g };

        // A past speech event calls for participants even when an older
        // parser gave high confidence to a present request on the same noun.
        let recall = |a: &Analysis| message(a).as_ref().is_some_and(|m|
            crate::answers::recall::asks(g.sim.world(), listener, u.speaker, m));
        let personal = !native && dialogue::personal_ask(text);
        let paths = if native || projected_form.is_some() { Vec::new() } else { dialogue::candidates(text) };
        let parsed = projected_form.is_some() || !paths.is_empty();
        let candidate = dialogue::choose(paths);
        let graph_name = proposed.as_ref().and_then(|_| {
            projected_form.map(|(name, _)| name.clone()).or_else(|| candidate.as_ref().map(|c| c.name().to_owned()))
        });
        let form = projected_form.map(|(_, form)| form.clone()).or_else(|| candidate.map(|c| c.form));
        let dependent = form.as_ref().is_some_and(Form::needs_context);
        let can_fill_slot = !parsed || matches!(form, Some(Form::Nominal(_) | Form::Where));
        if parsed && form.is_none() {
            source = Source::Competing;
            analysis = moves::fragment();
            reading.dialogue = Dialogue::Unclear;
        } else if let Some(Form::Memory { event, item }) = form {
            let chosen = (event == Concept::Ask).then(|| read::implicit_recall(text, cx)).flatten().unwrap_or(analysis);
            if message(&chosen).is_some_and(|m| moves::matches_past(&m, event, item)) && recall(&chosen) {
                source = Source::PastEvent;
                analysis = chosen;
            } else {
                source = Source::UnresolvedPastEvent;
                analysis = moves::fragment();
                reading.dialogue = Dialogue::UnresolvedRecall;
            }
        } else if let Some(candidate) = personal.then(|| read::implicit_recall(text, cx)).flatten().filter(&recall) {
            source = Source::PastAskForAddressee;
            analysis = candidate;
        } else if let (Some(Form::Topic(item)), Some(c)) = (&form, current.filter(|c| c.follow_topic.is_some())) {
            // Both the direct inventory reading and a continuation can be
            // grammatical. A fresh memory check predicts a change of topic
            // within that question, carrying even its day and participants.
            if let Some(candidate) = substitute(c, *item).filter(|a| !matches!(c.follow_topic, Some((Concept::Ask, _))) || recall(a))
                .filter(|a| attention(a) >= TRACK_REFERENCE) {
                source = Source::PrecedingTopic;
                analysis = candidate;
            } else {
                source = Source::AmbiguousFollowUp;
                analysis = moves::fragment();
                reading.dialogue = Dialogue::WhichQuestion;
            }
        } else if let Some(form) = form {
            source = Source::Construction;
            let bind = |candidate: &Analysis| {
                if attention(candidate) >= TRACK_REFERENCE { preceding } else { Anchor::None }
            };
            (analysis, reading.dialogue) = match form {
                Form::Memory { .. } => unreachable!("checked against event reader above"),
                Form::Detail(d) => (moves::detail(d), Dialogue::Ordinary),
                Form::Alias(alias) => {
                    reading.completed = Some(alias.surface().into());
                    (moves::alias(alias), Dialogue::Ordinary)
                }
                Form::Confirmation(yes) => match preceding {
                    Anchor::Correction(d) if yes && attention(&analysis) >= TRACK_REFERENCE => {
                        reading.completed = Some(d.question().into());
                        (moves::detail(d), Dialogue::Ordinary)
                    }
                    Anchor::Correction(_) => (moves::fragment(), Dialogue::DropWord),
                    Anchor::Price { .. } if yes => match exchange.focused() {
                        Some((q, item)) if attention(&analysis) >= TRACK_REFERENCE =>
                            (moves::goods(Goods::Take { pair: false }, item, Some(q.qty.into()), Some(q.thing.0)), Dialogue::Take(q)),
                        _ => (moves::fragment(), Dialogue::WhichItem),
                    },
                    _ => {
                        source = Source::Direct;
                        (analysis, Dialogue::Ordinary)
                    }
                },
                // "Some flour." to "What are you offering?": the goods are the speaker's to sell.
                Form::Nominal(item) if (preceding == Anchor::Offering && goods_word(item))
                    || (trading == Anchor::Offering && reply::kind_of(item).is_some()) => {
                    let candidate = moves::goods(Goods::OfferSale, item, None, None);
                    if attention(&candidate) >= TRACK_REFERENCE { (candidate, Dialogue::Ordinary) }
                    else { (moves::fragment(), Dialogue::WhichItem) }
                }
                Form::Roles { agent_is_listener } => {
                    let question = current.and_then(|c| c.asked.as_ref())
                        .and_then(|m| moves::roles_repaired(m, agent_is_listener))
                        .filter(|a| attention(a) >= TRACK_REFERENCE);
                    match question {
                        Some(question) => {
                            source = Source::PrecedingTopic;
                            (question, Dialogue::Ordinary)
                        }
                        None => (moves::fragment(), Dialogue::WhichQuestion),
                    }
                }
                Form::Nominal(_) => {
                    source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
                Form::Courtesy(act) => (moves::courtesy(act), Dialogue::Ordinary),
                Form::Meal(place) => (moves::meal(place), Dialogue::Ordinary),
                Form::SleepTonight => (moves::sleep_tonight(), Dialogue::Ordinary),
                Form::Acquaintance { name, when } => {
                    let dated = when != lingua::english::Time::Earlier;
                    let question = moves::acquaintance(name, when);
                    let action = if dated && (!self.organic.memory || !recall(&question)) {
                        Dialogue::UnresolvedRecall
                    } else { Dialogue::Ordinary };
                    (question, action)
                }
                // Somebody the listener has not met is answered as "Do you know ...?" is.
                Form::Closeness { name } => {
                    let met = crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(&name).filter(|&p| p != listener);
                    (moves::closeness(name), met.map_or(Dialogue::Ordinary, |p| Dialogue::Family(Family::Close(p))))
                }
                Form::Waiting { name: None } => (moves::waiting(None), Dialogue::Family(Family::Waiting(None))),
                Form::Waiting { name: Some(name) } => {
                    let met = crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(&name).filter(|&p| p != listener);
                    (moves::waiting(Some(name)), met.map_or(Dialogue::Ordinary, |p| Dialogue::Family(Family::Waiting(Some(p)))))
                }
                Form::Withdraw => (moves::withdrawal(), Dialogue::Withdraw),
                // Such a question means nothing without a thing the listener has just told.
                Form::Held(question) if story.is_some_and(|s| s.nearest(now))
                    || current.and_then(|c| c.claim.as_ref()).is_some_and(|c| c.shared(listener, u.speaker) && c.proposition.is_some()) => {
                    use dialogue::Held;
                    let known = match &question {
                        Held::HowKnow => Some(Known::HowKnow),
                        Held::WhoSays => Some(Known::WhoSays),
                        Held::WhoElse => Some(Known::WhoElse),
                        Held::SameSay { name } => crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(name)
                            .filter(|&p| p != listener).map(Known::SameSay),
                    };
                    (moves::held(&question), known.map_or(Dialogue::Ordinary, |k| Dialogue::Family(Family::Known(k))))
                }
                Form::Held(_) => {
                    source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
                Form::DisputeMatter { event, listener: own, name } => {
                    let met = name.as_deref().map(|n| crate::hear::met(&g.sim.world().people, &g.soc.minds, listener)(n));
                    let dialogue = match met {
                        Some(None) => Dialogue::Ordinary,
                        Some(whom) => Dialogue::Family(Family::Matter { event, whom }),
                        None => Dialogue::Family(Family::Matter { event, whom: own.then_some(listener) }),
                    };
                    (moves::dispute(event, own, name), dialogue)
                }
                Form::WhyLeft => (moves::why_left(), Dialogue::Family(Family::WhyLeft)),
                Form::Way { mine, goods, possible: _ } => (moves::way(mine, goods), Dialogue::Family(Family::Way { mine, goods })),
                Form::Wares => (moves::wares(), Dialogue::Ordinary),
                Form::ReportAnswer => (moves::previous_words(), Dialogue::Ordinary),
                Form::Repeat => (moves::repeat(), Dialogue::Ordinary),
                Form::Knowledge(item) => (moves::knowledge(item), Dialogue::Ordinary),
                Form::Condition { query, today } => (moves::condition(query, today), Dialogue::Condition(query)),
                Form::TakeNamed { item, count } => exchange.named(item, count),
                Form::TakeSelected => {
                    // A comparison must identify a particular object. It cannot
                    // fall through to the most recently priced one.
                    let id = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| match c.thing {
                        Arg::Thing { referent: Some(id), .. } if c.pred == Concept::Take && !c.neg => Some(id),
                        _ => None,
                    });
                    match current.and_then(|c| c.open.iter().find(|q| Some(q.thing.0) == id)) {
                        Some(q) if !analysis.ambiguous_ref && attention(&analysis) >= TRACK_REFERENCE =>
                            (analysis, Dialogue::Select(*q)),
                        _ => (moves::fragment(), Dialogue::WhichItem),
                    }
                }
                Form::GiveCoins(_) if current.is_none_or(|c| c.open.is_empty()) => {
                    source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
                Form::CheckPrice(proposed) => match exchange.focused() {
                    Some((offer, item)) if attention(&analysis) >= TRACK_REFERENCE =>
                        (moves::check_lot(item, u32::from(offer.qty), proposed), Dialogue::CheckPrice { offer, proposed }),
                    _ => (moves::fragment(), Dialogue::WhichItem),
                },
                Form::HighPrice | Form::TakeSingle | Form::GiveCoins(_) | Form::Counter(_) | Form::TakeCount(_) => {
                    match exchange.focused() {
                        Some((offer, item)) if attention(&analysis) >= TRACK_REFERENCE => match form {
                            Form::HighPrice => (moves::high_price(item), Dialogue::Ordinary),
                            Form::Counter(sum) | Form::GiveCoins(sum) => (moves::counter(sum), Dialogue::Take(offer)),
                            Form::TakeCount(n) => (moves::goods(Goods::Take { pair: false }, item, Some(n),
                                Some(offer.thing.0)), Dialogue::Take(offer)),
                            _ => (moves::goods(Goods::Take { pair: false }, item, Some(u32::from(offer.qty)),
                                Some(offer.thing.0)), Dialogue::Take(offer)),
                        },
                        _ => (moves::fragment(), Dialogue::WhichItem),
                    }
                }
                Form::Daypart(part) => (moves::daypart(part), Dialogue::Ordinary),
                Form::Origin => (moves::origin(), Dialogue::Ordinary),
                Form::Residence(reference) => {
                    use dialogue::Residence;
                    let resident = g.sim.world().people.get(listener.index());
                    let place = match reference {
                        Residence::Where => None,
                        Residence::Here => g.stands.iter().find(|s| s.who == u.speaker).and_then(|s| s.place),
                        Residence::There => match bind(&analysis) {
                            Anchor::Address(Concept::Work) => resident.map(|p| p.work),
                            Anchor::Address(Concept::Home) => resident.map(|p| p.home),
                            last => last.site().and_then(|site| {
                                let a = crate::answers::place::Ask { me: listener, asker: u.speaker, now, reg: Register::Plain, g };
                                crate::answers::place::route(&a, site, false).map(|p| p.id)
                            }),
                        },
                    }.map(|id| id.0);
                    if reference != Residence::Where && place.is_none() {
                        (moves::fragment(), Dialogue::WhichPlace)
                    } else { (moves::residence(place), Dialogue::Residence(place)) }
                }
                Form::Work(dialogue::Work::Open(None)) => {
                    let anchor = bind(&analysis);
                    let query = dialogue::Work::Open(anchor.site());
                    (moves::work(query), Dialogue::Work(query, anchor.site_id()))
                }
                Form::NamedWork { label, query } => {
                    let a = crate::answers::place::Ask { me: listener, asker: u.speaker, g, now, reg: Register::Plain };
                    let mut sites = crate::answers::place::known_places(&a).into_iter().filter(|id|
                        g.sim.world().places.get(id.index()).is_some_and(|p| p.name.eq_ignore_ascii_case(&label)));
                    let site = sites.next().filter(|_| sites.next().is_none()).map(|id| id.0);
                    (moves::work_about(query, Some(label)), Dialogue::Work(query, site))
                }
                Form::Work(dialogue::Work::Hours { place: None, when }) => {
                    let query = dialogue::Work::Hours { place: Some(Concept::Work), when };
                    (moves::work(query), Dialogue::Work(query, None))
                }
                Form::Work(query) => (moves::work(query), Dialogue::Work(query, None)),
                Form::SiteOwner => {
                    let anchor = local_site.unwrap_or_else(|| bind(&analysis));
                    if let Some(place) = anchor.site() {
                        let query = dialogue::Work::Owner(place);
                        (moves::work(query), Dialogue::Work(query, anchor.site_id()))
                    } else {
                        source = Source::Direct;
                        (analysis, Dialogue::Ordinary)
                    }
                }
                Form::SiteHours(when) => {
                    let anchor = local_site.unwrap_or_else(|| bind(&analysis));
                    match anchor.site() {
                        Some(place) => {
                            let query = dialogue::Work::Hours { place: Some(place), when };
                            let bound = if native && local_site.is_some() { analysis } else { moves::work(query) };
                            (bound, Dialogue::Work(query, anchor.site_id()))
                        }
                        None => (moves::fragment(), Dialogue::WhichPlace),
                    }
                }
                Form::TradeRole(trade) => (moves::who_has_trade(trade), Dialogue::Ordinary),
                Form::Route { query, destination } => {
                    let projected_local = native && local_site.is_some() && destination.is_none() && query != Route::Continue;
                    let anchor = local_site.unwrap_or_else(|| bind(&analysis));
                    let last = match anchor {
                        Anchor::Place { destination, query, .. } => Some((destination, Some(query))),
                        Anchor::Work(work, _) => work.site().map(|place| (place, None)),
                        _ => None,
                    };
                    let kind = if query == Route::Continue { last.and_then(|(_, q)| q) } else { Some(query) };
                    // "How far is it?" is about the very place last spoken of, not the nearest of its kind.
                    let exact = match anchor {
                        Anchor::Place { id, .. } if destination.is_none() => id,
                        _ => None,
                    };
                    match (kind, destination.or_else(|| last.map(|(place, _)| place))) {
                        (Some(query), Some(destination)) =>
                            (if projected_local { analysis } else { moves::route(query, destination) }, match exact {
                                Some(id) => Dialogue::Site { id, kind: destination, query },
                                None => Dialogue::Route { destination, query },
                            }),
                        (None, Some(destination)) if matches!(anchor, Anchor::Work(..)) => {
                            let Anchor::Work(work, _) = anchor else { unreachable!() };
                            let query = work.about(destination).expect("a workplace question with a site");
                            (moves::work(query), Dialogue::Work(query, None))
                        }
                        (None, _) => {
                            source = Source::Direct;
                            (analysis, Dialogue::Ordinary)
                        }
                        _ => (moves::fragment(), Dialogue::WhichPlace),
                    }
                }
                Form::Kin(Kin::Residence) if matches!(bind(&analysis), Anchor::AbsentKin(_)) => {
                    let Anchor::AbsentKin(subject) = preceding else { unreachable!() };
                    (moves::fragment(), Dialogue::AbsentKin(subject))
                }
                Form::Kin(q) => {
                    let subject = match q {
                        Kin::Partner | Kin::Spouse => Some(Concept::Spouse),
                        Kin::Children => Some(Concept::Child),
                        Kin::FamilyNear | Kin::Housemates => Some(Concept::Family),
                        Kin::Residence => match bind(&analysis) {
                            Anchor::Family(subject) => Some(subject),
                            _ => None,
                        },
                    };
                    match subject {
                        Some(group) => (moves::kin(q, group), Dialogue::Kin(q, group)),
                        None => (moves::fragment(), Dialogue::WhichPeople),
                    }
                }
                Form::Notice(topic) => (moves::notice(topic), Dialogue::Notice(topic)),
                Form::DayAccount { yesterday } => (moves::day_account(yesterday), Dialogue::Ordinary),
                Form::Continue if preceding == Anchor::News => (moves::notice(Notice::More), Dialogue::Notice(Notice::More)),
                Form::Continue | Form::Story(dialogue::Story::Next) if story.is_some_and(|s| s.alive(now)) => {
                    source = Source::PrecedingTopic;
                    (moves::notice(Notice::More), Dialogue::DayMore(story.map_or(0, |s| s.day)))
                }
                Form::Story(question @ (dialogue::Story::First | dialogue::Story::Last)) if story.is_some_and(|s| s.alive(now)) =>
                    (moves::story(question), Dialogue::Story(question)),
                Form::Story(dialogue::Story::Again) if story.is_some_and(|s| s.alive(now)) => {
                    source = Source::PrecedingTopic;
                    (moves::story(dialogue::Story::Again), Dialogue::DayAccount(story.map(|s| s.day)))
                }
                Form::Story(dialogue::Story::Stop) if story.is_some_and(|s| s.alive(now)) =>
                    (moves::story(dialogue::Story::Stop), Dialogue::Story(dialogue::Story::Stop)),
                // A reference to a story can use only a part this visitor heard.
                Form::Story(dialogue::Story::About(thing)) => {
                    let topic = crate::memory::Topic::Thing(lingua::mcl::legend::name_of(thing.mcl()));
                    let found = story.filter(|s| s.alive(now)).map_or_else(Vec::new, |s| self.memory.of(listener).into_iter()
                        .filter(|m| s.told.contains(&m.fp) && crate::memory::topic_of(&m.msg) == Some(topic))
                        .map(|m| m.fp).take(2).collect());
                    match found.as_slice() {
                        [fp] => (moves::story(dialogue::Story::About(thing)), Dialogue::StoryOf(*fp)),
                        [] => {
                            source = Source::Direct;
                            (analysis, Dialogue::Ordinary)
                        }
                        _ => (moves::fragment(), Dialogue::Unclear),
                    }
                }
                Form::Story(question) if story.is_some_and(|s| s.nearest(now)) => (moves::story(question), Dialogue::Story(question)),
                Form::Why if preceding == Anchor::None && story.is_some_and(|s| s.nearest(now)) =>
                    (moves::story(dialogue::Story::Why), Dialogue::Story(dialogue::Story::Why)),
                // With no story these are questions like any other.
                Form::Continue | Form::Story(_) => {
                    source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
                Form::Personal(topic) => {
                    let item = if topic == Personal::Purpose && attention(&analysis) >= TRACK_REFERENCE {
                        exchange.subject()
                    } else { None };
                    let candidate = if topic == Personal::Purpose && item.is_some() { analysis } else { moves::personal(topic) };
                    (candidate, Dialogue::Personal(topic, item))
                }
                Form::Goods { action, item, count } => {
                    let bound = exchange.bind(action, item, count).filter(|(a, _)|
                        (item.is_some() && action != Goods::CheckQuantity) || attention(a) >= TRACK_REFERENCE);
                    match bound {
                        Some(pair) => pair,
                        None if action == Goods::ReviseSum || action == Goods::ShortLoan => {
                            source = Source::Direct;
                            (analysis, Dialogue::Ordinary)
                        }
                        None => (moves::fragment(), Dialogue::WhichItem),
                    }
                }
                Form::Payment(Payment::Repay) if !matches!(preceding, Anchor::Loan { item: Concept::Coin, .. }) =>
                    (analysis, Dialogue::Ordinary),
                Form::Payment(action) => (moves::payment(action), Dialogue::Payment(action)),
                Form::LotBid { qty, coins } => match trading {
                    Anchor::Buyer { item, .. } if matches!(item, Concept::Grain | Concept::Wheat | Concept::Flour) => {
                        let candidate = moves::lot_bid(item, qty, coins);
                        if attention(&candidate) >= TRACK_REFERENCE { (candidate, Dialogue::Ordinary) }
                        else { (moves::fragment(), Dialogue::WhichItem) }
                    }
                    _ => (moves::fragment(), Dialogue::WhichItem),
                },
                Form::BringLot => match trading {
                    Anchor::Buyer { item, qty: Some(n), interested } if n > 1 => {
                        let candidate = moves::can_deliver(Some((item, n)), None);
                        if attention(&candidate) >= TRACK_REFERENCE { (candidate, Dialogue::DeliveryOffer { item, interested }) }
                        else { (moves::fragment(), Dialogue::WhichItem) }
                    }
                    _ => (moves::fragment(), Dialogue::WhichItem),
                },
                Form::CanPayLater(coins) => (moves::can_deliver(None, Some(coins)), Dialogue::Payment(Payment::Credit)),
                Form::Decline { item, today } => (moves::decline(item, today), Dialogue::DeclineItem(item)),
                Form::Topic(item) if matches!(preceding, Anchor::Buyer { .. } | Anchor::Offering) => {
                    let candidate = moves::goods(Goods::Bid, item, None, None);
                    if attention(&candidate) >= TRACK_REFERENCE {
                        (candidate, Dialogue::Ordinary)
                    } else { (moves::fragment(), Dialogue::WhichItem) }
                }
                Form::LocalSeller { ware, completion } => {
                    let seller = moves::local_seller(&ware, &completion, cx);
                    reading.completed = Some(completion);
                    (seller, Dialogue::Ordinary)
                }
                Form::Where => {
                    let topic = current.and_then(|c| c.location_topic(listener, u.speaker));
                    let work = moves::work_location();
                    let world = g.sim.world();
                    match topic {
                        Some(LocationTopic::OwnWork(place)) if addressed && attention(&work) >= TRACK_REFERENCE &&
                            world.people.get(listener.index()).is_some_and(|p| p.work == place) &&
                            !matches!(world.place(place).kind, world::PlaceKind::Home | world::PlaceKind::Farm) => {
                            source = Source::PrecedingTopic;
                            (work, Dialogue::Ordinary)
                        }
                        _ => {
                            source = Source::Direct;
                            (analysis, Dialogue::Ordinary)
                        }
                    }
                }
                Form::Why if matches!(preceding, Anchor::Loan { .. }) => {
                    if let Anchor::Loan { item, ground } = bind(&analysis) {
                        (moves::why_loan(item), Dialogue::RefusalReason(ground))
                    } else { (moves::fragment(), Dialogue::Unclear) }
                }
                Form::Why if matches!(preceding, Anchor::Referral(_)) => {
                    if let Anchor::Referral(trade) = bind(&analysis) {
                        (moves::referral(trade), Dialogue::Referral { trade, matched: true })
                    } else {
                        (moves::fragment(), Dialogue::Unclear)
                    }
                }
                Form::Why => match bind(&analysis) {
                    Anchor::NoStock { item, lied: false } => (moves::why_stock(Some(item)), Dialogue::StockReason(item)),
                    Anchor::NoWares => (moves::why_stock(None), Dialogue::WaresReason),
                    // With `basis` the reason of the last refusal is remembered (answers/recall.rs), and "Why what?" is
                    // said when there was none.
                    _ if self.organic.basis && self.organic.memory => {
                        source = Source::Direct;
                        (analysis, Dialogue::Ordinary)
                    }
                    _ => (moves::fragment(), Dialogue::WhichReason),
                },
                Form::Topic(_) => {
                    source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
                Form::Trade { barter } => (moves::invitation(), Dialogue::Invite { barter }),
                Form::Challenge { why, past, aspect } => {
                    let candidate = moves::challenge(why, past, aspect);
                    let claim = current.and_then(|c| c.claim.as_ref())
                        .filter(|claim| claim.shared(listener, u.speaker) && attention(&candidate) >= TRACK_REFERENCE);
                    let question = match claim.and_then(|c| c.proposition.as_deref()) {
                        Some(topic) => moves::challenge_about(why, past, aspect, Some(topic)),
                        None => candidate,
                    };
                    let topic = claim.and_then(|c| c.proposition.as_ref()).map(|m| m.fingerprint());
                    (question, Dialogue::Challenge { why, lied: claim.map(|c| c.lied), topic })
                }
                Form::WhyTrade(trade) => {
                    let candidate = moves::referral(trade);
                    let matched = bind(&candidate) == Anchor::Referral(trade);
                    (candidate, Dialogue::Referral { trade, matched })
                }
                Form::All => {
                    // This fragment has no set of its own. Bind it only while
                    // attending to the previous objection or request for words.
                    let fragment = moves::fragment();
                    let claims = match bind(&fragment) {
                        Anchor::Dispute => Some(true),
                        Anchor::Words => Some(false),
                        _ => None,
                    };
                    (fragment, Dialogue::All { claims })
                }
                Form::Rephrase => (moves::fragment(), Dialogue::Rephrase),
            };
        } else if personal && !recall(&analysis) {
            // A named third person, unresolved topic or unsupported time is
            // never a default licence to ask the current listener about stock.
            source = Source::UnresolvedSpeechEvent;
            analysis = moves::fragment();
            reading.dialogue = Dialogue::UnresolvedRecall;
        }
        if !native && source == Source::Direct && can_fill_slot {
            if let Some((line, joined)) = question.and_then(|q| graph::complete(&q.original, &q.trouble, text, cx)) {
                source = Source::OpenSlot;
                analysis = joined;
                if let Some(Form::Route { query, destination: Some(destination) }) = dialogue::construction(&line) {
                    analysis = moves::route(query, destination);
                    reading.dialogue = Dialogue::Route { destination, query };
                }
                reading.completed = Some(line);
            }
        }
        // What the line left open on purpose is settled here as open: nothing said before may fill it,
        // and it is no gap to ask about.
        if reading.dialogue == Dialogue::Ordinary {
            let unread = !analysis.unknown.is_empty() || !analysis.class_only.is_empty();
            let bound = match analysis.sentences.as_slice() {
                [_] if message(&analysis).and_then(|m| crate::answers::buying::asked(&m, unread))
                    == Some(crate::answers::buying::Offered::Unsaid) => Some(Dialogue::AskedToBuy),
                [r] if !unread => r.utt.content.as_ref().and_then(|c| {
                    use crate::answers::place::{sought, Ask, Sought};
                    let a = Ask { me: listener, asker: u.speaker, now, reg: Register::Plain, g };
                    sought(&a, r.utt.act, c).map(|found| match found {
                        Sought::Place { id, kind, query } => Dialogue::Site { id: id.0, kind, query },
                        Sought::Unsettled => Dialogue::WhichPlace,
                    })
                }),
                _ => None,
            };
            if let Some(bound) = bound {
                analysis.missing.clear();
                reading.dialogue = bound;
            }
        }
        let meaning = message(&analysis);
        if reading.dialogue == Dialogue::Ordinary {
            if let Some(day) = meaning.as_ref().and_then(crate::answers::day::request) {
                reading.dialogue = Dialogue::DayAccount(day.resolve(now));
            }
        }
        if (!self.organic.memory && personal) || meaning.as_ref().is_some_and(|m| {
            crate::answers::recall::past_deal(m) && (!self.organic.memory ||
                !crate::answers::recall::asks(g.sim.world(), listener, u.speaker, m))
        }) {
            reading.dialogue = Dialogue::UnresolvedRecall;
        }
        if !native && source == Source::Direct && reading.dialogue == Dialogue::Ordinary && reading.completed.is_none() && !recall(&analysis) {
            reading.gap = graph::trouble(text, &analysis);
            if let Some(Trouble { kind: Gap::Unknown { span, .. }, .. }) = &reading.gap {
                if let Some(detail) = dialogue::suggest(text, *span) {
                    source = Source::PredictedWord;
                    reading.gap = None;
                    reading.dialogue = Dialogue::CheckWord(detail);
                    analysis = moves::fragment();
                }
            }
        }
        let level = attention(&analysis);
        reading.independent = !dependent && reading.gap.is_none() && level >= TRACK_REFERENCE &&
            matches!(analysis.sentences.as_slice(), [r] if matches!(r.utt.act, Act::AskWh(_) | Act::AskIf)
                && r.utt.content.is_some());
        reading.level = Some(level);
        let trace = proposed.map(|old| {
            let last = current.and_then(|c| c.exchange.as_ref()).map(|e| e.question);
            let graph = graph_name.as_deref().unwrap_or("-");
            let source = source.label();
            format!("{source}, {:?}, graph {graph}, anchor {preceding:?}, attention {level}, gap {:?}, prior question {last:?}, base {old}", reading.dialogue, reading.gap)
        });
        reading.graph = graph_name;
        reading.reader = Some(reader);
        Choice { analysis, reading, trace }
    }
}
