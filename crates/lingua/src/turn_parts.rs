//! The children of a composition and the turn that holds them, with the state each child was read in. Pure data: the
//! tongue's reader builds a `Turn` (`Hearing::turns`); the town reads its accessors.

use crate::asked::Form;
use crate::speech_plan::{Analysis, Reading};
use crate::concepts::Concept;
use crate::learn_kinds::Attr;
use crate::mcl::{Act, Certainty, Op};
use crate::mcl::answer::Register;
use grammar::Parse;

/// One child with its original byte range and the direct form accepted
/// by both existing readers. The range excludes the joining punctuation.
#[derive(Clone, Debug)]
pub struct Question {
    pub span: (usize, usize),
    pub(crate) child: QuestionChild,
    /// The local construction and meaning needed by the listener's binding policy.
    pub form: Option<(String, Form)>,
}

/// How a child was read. It is kept in the result, so that nobody takes synthetic wording for a graph the chart or a
/// recipe gave (docs/lingua.md 22.22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChildState {
    /// A graph from the chart, a recipe or a typed projection of a dialogue form.
    Projected,
    /// Synthetic wording: a reading made by matching the shape of its words, or the plain wording of a form that the
    /// older reader reads again.
    Compatibility,
    /// No reading: the child is named and nothing is made of it.
    Unresolved,
}

#[derive(Clone, Debug)]
pub(crate) enum QuestionChild {
    Projected(Box<Reading>, Option<Box<str>>),
    /// A reading made by matching the shape of the words of the child, kept for children with no graph reading.
    Shaped(Box<Reading>, Option<Box<str>>),
    Compatibility(String),
    Unresolved,
    /// The child is itself a composition of questions (see `nested`), read within the turn's limits.
    Composed(Box<Turn>),
    /// A composition inside a composition deeper than `MAX_NESTING` allows: named, and nothing is made of it.
    Beyond,
}

impl Question {
    /// How this child was read.
    pub fn state(&self) -> ChildState {
        match &self.child {
            QuestionChild::Projected(..) => ChildState::Projected,
            QuestionChild::Shaped(..) | QuestionChild::Compatibility(_) => ChildState::Compatibility,
            QuestionChild::Unresolved | QuestionChild::Beyond => ChildState::Unresolved,
            // a composition is as well read as its worst child
            QuestionChild::Composed(turn) => turn.questions.iter().map(Question::state).max().unwrap_or(ChildState::Unresolved),
        }
    }

    /// The composition this child is, when it is one.
    pub fn inner(&self) -> Option<&Turn> {
        match &self.child {
            QuestionChild::Composed(turn) => Some(turn),
            _ => None,
        }
    }

    /// Analysis of this child from its own graph, without reading its diagnostic wording.
    pub fn analysis(&self) -> Option<Analysis> {
        self.reading().cloned().map(Analysis::from_reading)
    }

    pub fn reading(&self) -> Option<&Reading> {
        match &self.child {
            QuestionChild::Projected(reading, _) | QuestionChild::Shaped(reading, _) => Some(reading),
            QuestionChild::Compatibility(_) | QuestionChild::Unresolved | QuestionChild::Beyond | QuestionChild::Composed(_) => None,
        }
    }

    pub fn surface<'a>(&'a self, original: &'a str) -> Option<&'a str> {
        match &self.child {
            QuestionChild::Projected(..) | QuestionChild::Shaped(..) | QuestionChild::Composed(_) => original.get(self.span.0..self.span.1),
            QuestionChild::Compatibility(line) => Some(line),
            QuestionChild::Unresolved | QuestionChild::Beyond => None,
        }
    }

    /// The wording used when this construction completes a child in direct order.
    pub fn completion<'a>(&'a self, original: &'a str) -> Option<&'a str> {
        match &self.child {
            QuestionChild::Projected(_, Some(line)) | QuestionChild::Shaped(_, Some(line)) => Some(line),
            _ => self.surface(original),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Turn {
    pub(crate) parse: Parse,
    pub(crate) embedded: bool,
    pub(crate) incomplete: bool,
    pub greeting: bool,
    /// A "no" stood in front of the question: the listener's last reading was wrong, and the questions
    /// say again what was meant.
    pub denies: bool,
    pub(crate) denial: Option<(usize, usize)>,
    pub listener: Option<String>,
    pub questions: Vec<Question>,
    /// The bytes of the questions past the move limit of the whole turn, children of children included.
    pub(crate) over: Option<(usize, usize)>,
}

impl Turn {
    pub fn name(&self) -> &str {
        &self.parse.tree.nodes[0].sym
    }
    /// The bytes of the "no" that denies the reading before it.
    pub fn denial(&self) -> Option<std::ops::Range<usize>> {
        self.denial.map(|(from, to)| from..to)
    }
    pub fn is_embedded(&self) -> bool {
        self.embedded
    }

    pub fn is_incomplete(&self) -> bool {
        self.incomplete || self.count(ChildState::Unresolved) > 0
    }

    /// How many of the children were read in this state.
    pub fn count(&self, state: ChildState) -> usize {
        self.questions.iter().filter(|q| q.state() == state).count()
    }

    /// The questions that are read as such, in the order said: the children, and the children of a child that is itself a
    /// composition, in its place.
    pub fn leaves(&self) -> Vec<&Question> {
        let mut out = Vec::new();
        for question in &self.questions {
            match question.inner() {
                Some(inner) => out.extend(inner.leaves()),
                None => out.push(question),
            }
        }
        out
    }

    /// How many compositions stand in one another here: one for a turn of plain questions.
    pub fn depth(&self) -> usize {
        1 + self.questions.iter().filter_map(Question::inner).map(Turn::depth).max().unwrap_or(0)
    }

    /// The bytes the turn does not hold because they lie past a limit: a composition deeper than `MAX_NESTING`, or more
    /// questions than a turn has moves. The listener names them as a gap, never drops them in silence.
    pub fn beyond_limit(&self) -> Option<(usize, usize)> {
        self.over.or_else(|| {
            self.questions.iter().find_map(|q| match (&q.child, q.inner()) {
                (QuestionChild::Beyond, _) => Some(q.span),
                (_, Some(inner)) => inner.beyond_limit(),
                _ => None,
            })
        })
    }

    /// The turn with every span moved `by` bytes on: a composition read from a part of a line stands in the line.
    pub(crate) fn shifted(mut self, by: usize) -> Turn {
        self.shift(by);
        self
    }

    fn shift(&mut self, by: usize) {
        let moved = |(from, to): (usize, usize)| (from + by, to + by);
        self.denial = self.denial.map(moved);
        self.over = self.over.map(moved);
        for question in &mut self.questions {
            question.span = moved(question.span);
            if let QuestionChild::Composed(inner) = &mut question.child {
                inner.shift(by);
            }
        }
    }

    pub fn rank(&self) -> (bool, u32) {
        (!self.embedded, self.parse.penalty)
    }
}


// What the hearer's other readers hand to the town (formulas, bare quantities, local names).

/// What a formula is for in talk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Greeting,
    Farewell,
    Thanks,
    Apology,
    /// A softener on a request: "please", "would you mind".
    Softener,
    Agreement,
    Refusal,
    Hesitation,
    Hedge,
    Intensifier,
    /// A marker that gives, keeps or asks for the turn: "go on", "hold on".
    TurnTaking,
    TopicShift,
    Sequencing,
    Contrast,
    Cause,
    Conclusion,
    AttentionGetter,
    Surprise,
    Sympathy,
    /// A formula of courtesy with no act of its own: "you're welcome", "bless you". Added in 5L8.
    Politeness,
    /// Praise as a formula of its own: "well done", "congratulations". Added in 5L8.
    Compliment,
}

/// The functions of a formula that the legend has no type for yet. Each is a mode of the
/// Discourse layer: what is presented, what is in focus, who holds the turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Discourse {
    /// The next proposition goes against the last.
    Contrast,
    /// The next proposition follows from the last.
    Conclude,
    /// The next item comes next in a sequence (first, then, finally).
    Order,
    /// The speaker moves to another subject.
    Shift,
    /// The speaker keeps or gives the turn.
    Floor,
    /// Calls for the hearer's attention.
    Attend,
    /// The speaker is finding the words; nothing of the point is said yet.
    Hesitate,
    /// Puts the adjective or act it goes with in focus, and raises its strength.
    Focus,
}

/// What a formula does: its reading, named by the types of the legend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Does {
    /// An act of the legend.
    Act(Act),
    /// A certainty of the act it goes with: a hedge or a firm word.
    Certainty(Certainty),
    /// A register: politeness is `Polite`, warmth `Warm`.
    Register(Register),
    /// An operator between propositions: cause, condition, sequence.
    Operator(Op),
    /// A function of the Discourse layer that the legend has no type for.
    Discourse(Discourse),
}

/// One formula: its text as written, its kind and its reading.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Formula {
    pub text: &'static str,
    pub kind: Kind,
    pub does: Does,
}

/// What a bare fragment says: how many, in what container, of what good. Each part is optional; at
/// least one is present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BareQuantity {
    /// The count: a number in digits or words, "a" or "an" as one. `None` for "some" and "the".
    pub qty: Option<u32>,
    /// The container: a bag, a basket, a bowl, a cup.
    pub unit: Option<Concept>,
    /// The good named, by its own noun or after "of".
    pub good: Option<Concept>,
}

/// A name made of ordinary words: the phrase, the kind of thing it names (its parent in the entry the town keeps) and the facts it
/// says of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LocalName {
    pub phrase: String,
    pub kind: Concept,
    pub told: Vec<Attr>,
}

/// The words supporting a move are kept with its interpretation. The parse
/// includes the named children, their token ranges and the chart penalty.
pub struct Candidate {
    pub form: Form,
    pub parse: Parse,
}

impl Candidate {
    pub fn name(&self) -> &str {
        &self.parse.tree.nodes[0].sym
    }
}

/// A checked direct question and its local binding rule, when one is needed.
pub struct DirectQuestion {
    pub analysis: Analysis,
    pub form: Option<(String, Form)>,
}
