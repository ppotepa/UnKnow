//! Formulas: fixed expressions and discourse markers, each with what it does (packet 5L8,
//! docs/lingua.md#text-and-byte-forms and 15).
//!
//! A formula is a phrase the reader can take whole ("thank you", "by the way", "I'm afraid",
//! "well,"). Each row of [`TABLE`] gives its text as written, its [`Kind`] (what it is for in talk)
//! and its [`Does`]: the reading, which is a type of the legend and never a word. The reading is
//! an act of [`mcl::Act`] ("thank you" is `Thank`), a certainty of [`mcl::Certainty`] ("I think" is
//! `Think`), a register of [`english::Register`] (politeness is `Polite`), an operator of
//! [`mcl::Op`] ("because" is `Because`, "so that" is `SoThat`), or a [`Discourse`] function, which
//! is the part of the Discourse layer (docs/lingua.md#text-and-byte-forms) that the legend has no type for
//! yet: contrast, conclusion, topic shift, focus, turn-taking, attention and hesitation.
//!
//! The entries are written by hand. Matching is case-insensitive and ignores a final mark and
//! spacing: [`formula`]. This module is not wired into the reader yet: packet 5L4 (`english/read.rs`
//! and the constructions) is what takes a formula whole before it parses words.

use super::Register;
use crate::mcl::{Act, Certainty, IfKind, Op};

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

impl Kind {
    /// Every kind, in declaration order.
    pub const ALL: [Kind; 21] = [
        Kind::Greeting,
        Kind::Farewell,
        Kind::Thanks,
        Kind::Apology,
        Kind::Softener,
        Kind::Agreement,
        Kind::Refusal,
        Kind::Hesitation,
        Kind::Hedge,
        Kind::Intensifier,
        Kind::TurnTaking,
        Kind::TopicShift,
        Kind::Sequencing,
        Kind::Contrast,
        Kind::Cause,
        Kind::Conclusion,
        Kind::AttentionGetter,
        Kind::Surprise,
        Kind::Sympathy,
        Kind::Politeness,
        Kind::Compliment,
    ];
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

const fn f(text: &'static str, kind: Kind, does: Does) -> Formula {
    Formula { text, kind, does }
}

/// The table of formulas. Each text appears once (compared without case, final mark or
/// spacing); variants count separately: "thanks", "thank you", "thanks a lot", "many thanks".
pub const TABLE: &[Formula] = &[
    // Greeting
    f("hello", Kind::Greeting, Does::Act(Act::Greet)),
    f("hi", Kind::Greeting, Does::Act(Act::Greet)),
    f("good morning", Kind::Greeting, Does::Act(Act::Greet)),
    f("good afternoon", Kind::Greeting, Does::Act(Act::Greet)),
    f("good evening", Kind::Greeting, Does::Act(Act::Greet)),
    f("howdy", Kind::Greeting, Does::Act(Act::Greet)),
    f("good to see you", Kind::Greeting, Does::Act(Act::Greet)),
    f("nice to see you", Kind::Greeting, Does::Act(Act::Greet)),
    f("long time no see", Kind::Greeting, Does::Act(Act::Greet)),
    f("how are you", Kind::Greeting, Does::Act(Act::Greet)),
    f("what's up", Kind::Greeting, Does::Act(Act::Greet)),
    f("how's it going", Kind::Greeting, Does::Act(Act::Greet)),
    f("hello there", Kind::Greeting, Does::Act(Act::Greet)),
    f("welcome", Kind::Greeting, Does::Act(Act::Greet)),
    f("nice to meet you", Kind::Greeting, Does::Act(Act::Introduce)),
    f("pleased to meet you", Kind::Greeting, Does::Act(Act::Introduce)),
    // Farewell
    f("goodbye", Kind::Farewell, Does::Act(Act::Farewell)),
    f("bye", Kind::Farewell, Does::Act(Act::Farewell)),
    f("bye for now", Kind::Farewell, Does::Act(Act::Farewell)),
    f("see you", Kind::Farewell, Does::Act(Act::Farewell)),
    f("see you later", Kind::Farewell, Does::Act(Act::Farewell)),
    f("see you soon", Kind::Farewell, Does::Act(Act::Farewell)),
    f("take care", Kind::Farewell, Does::Act(Act::Farewell)),
    f("farewell", Kind::Farewell, Does::Act(Act::Farewell)),
    f("good night", Kind::Farewell, Does::Act(Act::Farewell)),
    f("so long", Kind::Farewell, Does::Act(Act::Farewell)),
    f("catch you later", Kind::Farewell, Does::Act(Act::Farewell)),
    f("I have to go", Kind::Farewell, Does::Act(Act::Farewell)),
    f("have a nice day", Kind::Farewell, Does::Act(Act::Farewell)),
    f("good luck", Kind::Farewell, Does::Act(Act::Farewell)),
    // Thanks
    f("thanks", Kind::Thanks, Does::Act(Act::Thank)),
    f("thank you", Kind::Thanks, Does::Act(Act::Thank)),
    f("thanks a lot", Kind::Thanks, Does::Act(Act::Thank)),
    f("thank you so much", Kind::Thanks, Does::Act(Act::Thank)),
    f("many thanks", Kind::Thanks, Does::Act(Act::Thank)),
    f("thanks very much", Kind::Thanks, Does::Act(Act::Thank)),
    f("thanks a million", Kind::Thanks, Does::Act(Act::Thank)),
    f("thank you kindly", Kind::Thanks, Does::Act(Act::Thank)),
    f("much obliged", Kind::Thanks, Does::Act(Act::Thank)),
    f("much appreciated", Kind::Thanks, Does::Act(Act::Thank)),
    f("I appreciate it", Kind::Thanks, Does::Act(Act::Thank)),
    f("I owe you one", Kind::Thanks, Does::Act(Act::Thank)),
    f("cheers", Kind::Thanks, Does::Act(Act::Thank)),
    f("ta", Kind::Thanks, Does::Act(Act::Thank)),
    f("thanks for everything", Kind::Thanks, Does::Act(Act::Thank)),
    // Apology
    f("sorry", Kind::Apology, Does::Act(Act::Apologise)),
    f("I'm sorry", Kind::Apology, Does::Act(Act::Apologise)),
    f("I apologise", Kind::Apology, Does::Act(Act::Apologise)),
    f("I apologize", Kind::Apology, Does::Act(Act::Apologise)),
    f("my apologies", Kind::Apology, Does::Act(Act::Apologise)),
    f("I beg your pardon", Kind::Apology, Does::Act(Act::Apologise)),
    f("forgive me", Kind::Apology, Does::Act(Act::Apologise)),
    f("my bad", Kind::Apology, Does::Act(Act::Apologise)),
    f("oops", Kind::Apology, Does::Act(Act::Apologise)),
    f("whoops", Kind::Apology, Does::Act(Act::Apologise)),
    f("sorry about that", Kind::Apology, Does::Act(Act::Apologise)),
    f("I'm so sorry", Kind::Apology, Does::Act(Act::Apologise)),
    f("my mistake", Kind::Apology, Does::Act(Act::Apologise)),
    f("sorry to bother you", Kind::Apology, Does::Act(Act::Apologise)),
    // Request softener
    f("please", Kind::Softener, Does::Register(Register::Polite)),
    f("would you mind", Kind::Softener, Does::Register(Register::Polite)),
    f("could you possibly", Kind::Softener, Does::Register(Register::Polite)),
    f("would you be so kind", Kind::Softener, Does::Register(Register::Polite)),
    f("if you could", Kind::Softener, Does::Register(Register::Polite)),
    f("if you wouldn't mind", Kind::Softener, Does::Register(Register::Polite)),
    f("if you don't mind", Kind::Softener, Does::Register(Register::Polite)),
    f("if it's not too much trouble", Kind::Softener, Does::Register(Register::Polite)),
    f("I was wondering if", Kind::Softener, Does::Register(Register::Polite)),
    f("would it be possible", Kind::Softener, Does::Register(Register::Polite)),
    f("do you think you could", Kind::Softener, Does::Register(Register::Polite)),
    f("I'd appreciate it if", Kind::Softener, Does::Register(Register::Polite)),
    f("at your convenience", Kind::Softener, Does::Register(Register::Polite)),
    f("no rush", Kind::Softener, Does::Register(Register::Warm)),
    // Agreement
    f("yes", Kind::Agreement, Does::Act(Act::Confirm)),
    f("yeah", Kind::Agreement, Does::Act(Act::Confirm)),
    f("yep", Kind::Agreement, Does::Act(Act::Confirm)),
    f("sure", Kind::Agreement, Does::Act(Act::Confirm)),
    f("right", Kind::Agreement, Does::Act(Act::Confirm)),
    f("agreed", Kind::Agreement, Does::Act(Act::Confirm)),
    f("I agree", Kind::Agreement, Does::Act(Act::Confirm)),
    f("absolutely", Kind::Agreement, Does::Act(Act::Confirm)),
    f("exactly", Kind::Agreement, Does::Act(Act::Confirm)),
    f("of course", Kind::Agreement, Does::Act(Act::Confirm)),
    f("certainly", Kind::Agreement, Does::Act(Act::Confirm)),
    f("that's right", Kind::Agreement, Does::Act(Act::Confirm)),
    f("you're right", Kind::Agreement, Does::Act(Act::Confirm)),
    f("fair enough", Kind::Agreement, Does::Act(Act::Confirm)),
    f("sounds good", Kind::Agreement, Does::Act(Act::Accept)),
    f("works for me", Kind::Agreement, Does::Act(Act::Accept)),
    // Refusal
    f("no", Kind::Refusal, Does::Act(Act::Refuse)),
    f("nope", Kind::Refusal, Does::Act(Act::Refuse)),
    f("no way", Kind::Refusal, Does::Act(Act::Refuse)),
    f("not really", Kind::Refusal, Does::Act(Act::Refuse)),
    f("I can't", Kind::Refusal, Does::Act(Act::Refuse)),
    f("I won't", Kind::Refusal, Does::Act(Act::Refuse)),
    f("I'm not going to", Kind::Refusal, Does::Act(Act::Refuse)),
    f("no thanks", Kind::Refusal, Does::Act(Act::Refuse)),
    f("no, thank you", Kind::Refusal, Does::Act(Act::Refuse)),
    f("I'd rather not", Kind::Refusal, Does::Act(Act::Refuse)),
    f("I'm afraid not", Kind::Refusal, Does::Act(Act::Refuse)),
    f("count me out", Kind::Refusal, Does::Act(Act::Refuse)),
    f("I don't think so", Kind::Refusal, Does::Act(Act::Deny)),
    // Hesitation
    f("well", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("um", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("umm", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("uh", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("er", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("erm", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("hmm", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("hm", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("ah", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("let me think", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("let me see", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("let's see", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("how do I put this", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    f("you know", Kind::Hesitation, Does::Discourse(Discourse::Hesitate)),
    // Hedge
    f("I think", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("I believe", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("I suppose", Kind::Hedge, Does::Certainty(Certainty::Guess)),
    f("I guess", Kind::Hedge, Does::Certainty(Certainty::Guess)),
    f("I'd say", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("I'm not sure", Kind::Hedge, Does::Certainty(Certainty::DontKnow)),
    f("I don't know", Kind::Hedge, Does::Certainty(Certainty::DontKnow)),
    f("I have no idea", Kind::Hedge, Does::Certainty(Certainty::DontKnow)),
    f("no idea", Kind::Hedge, Does::Certainty(Certainty::DontKnow)),
    f("probably", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("maybe", Kind::Hedge, Does::Certainty(Certainty::Guess)),
    f("perhaps", Kind::Hedge, Does::Certainty(Certainty::Guess)),
    f("apparently", Kind::Hedge, Does::Certainty(Certainty::Heard)),
    f("they say", Kind::Hedge, Does::Certainty(Certainty::Heard)),
    f("sort of", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("I'm afraid", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("as far as I know", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("it seems", Kind::Hedge, Does::Certainty(Certainty::Think)),
    f("I'm sure", Kind::Hedge, Does::Certainty(Certainty::Sure)),
    f("I know", Kind::Hedge, Does::Certainty(Certainty::Sure)),
    f("I doubt it", Kind::Hedge, Does::Act(Act::Doubt)),
    // Intensifier
    f("very", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("really", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("quite", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("extremely", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("totally", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("utterly", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("terribly", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("awfully", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("incredibly", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("truly", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("highly", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("completely", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("particularly", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    f("so very", Kind::Intensifier, Does::Discourse(Discourse::Focus)),
    // Turn-taking
    f("go on", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("go ahead", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("carry on", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("your turn", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("you go first", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("please continue", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("you were saying", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("I'm listening", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("I'm all ears", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("let me finish", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("can I add something", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("one more thing", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("wait", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("hold on", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("hold that thought", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    f("okay so", Kind::TurnTaking, Does::Discourse(Discourse::Floor)),
    // Topic shift
    f("by the way", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("by the by", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("anyway", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("anyhow", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("speaking of which", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("on another note", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("changing the subject", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("moving on", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("that reminds me", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("incidentally", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("as for", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("as to", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("regarding", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("on that note", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    f("back to", Kind::TopicShift, Does::Discourse(Discourse::Shift)),
    // Sequencing
    f("first", Kind::Sequencing, Does::Discourse(Discourse::Order)),
    f("first of all", Kind::Sequencing, Does::Discourse(Discourse::Order)),
    f("to begin with", Kind::Sequencing, Does::Discourse(Discourse::Order)),
    f("next", Kind::Sequencing, Does::Discourse(Discourse::Order)),
    f("then", Kind::Sequencing, Does::Discourse(Discourse::Order)),
    f("finally", Kind::Sequencing, Does::Discourse(Discourse::Order)),
    f("at last", Kind::Sequencing, Does::Discourse(Discourse::Order)),
    f("after that", Kind::Sequencing, Does::Operator(Op::After)),
    f("afterwards", Kind::Sequencing, Does::Operator(Op::After)),
    f("since then", Kind::Sequencing, Does::Operator(Op::After)),
    f("later", Kind::Sequencing, Does::Operator(Op::After)),
    f("before that", Kind::Sequencing, Does::Operator(Op::Before)),
    f("meanwhile", Kind::Sequencing, Does::Operator(Op::While)),
    f("at the same time", Kind::Sequencing, Does::Operator(Op::While)),
    f("while", Kind::Sequencing, Does::Operator(Op::While)),
    // Contrast
    f("but", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("however", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("although", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("though", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("yet", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("still", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("even so", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("on the other hand", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("whereas", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("nevertheless", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("all the same", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("in contrast", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("that said", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("on the contrary", Kind::Contrast, Does::Discourse(Discourse::Contrast)),
    f("otherwise", Kind::Contrast, Does::Operator(Op::If(IfKind::Counter))),
    // Cause
    f("because", Kind::Cause, Does::Operator(Op::Because)),
    f("since", Kind::Cause, Does::Operator(Op::Because)),
    f("as", Kind::Cause, Does::Operator(Op::Because)),
    f("seeing as", Kind::Cause, Does::Operator(Op::Because)),
    f("given that", Kind::Cause, Does::Operator(Op::Because)),
    f("due to", Kind::Cause, Does::Operator(Op::Because)),
    f("owing to", Kind::Cause, Does::Operator(Op::Because)),
    f("because of", Kind::Cause, Does::Operator(Op::Because)),
    f("thanks to", Kind::Cause, Does::Operator(Op::Because)),
    f("on account of", Kind::Cause, Does::Operator(Op::Because)),
    f("so that", Kind::Cause, Does::Operator(Op::SoThat)),
    f("in order that", Kind::Cause, Does::Operator(Op::SoThat)),
    f("in order to", Kind::Cause, Does::Operator(Op::SoThat)),
    f("so as to", Kind::Cause, Does::Operator(Op::SoThat)),
    f("with the aim of", Kind::Cause, Does::Operator(Op::SoThat)),
    // Conclusion
    f("so", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("therefore", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("thus", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("hence", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("consequently", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("as a result", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("in conclusion", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("to conclude", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("in short", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("all in all", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("in summary", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("to sum up", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("that means", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    f("that's why", Kind::Conclusion, Does::Discourse(Discourse::Conclude)),
    // Attention getter
    f("hey", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("listen", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("look", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("oi", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("psst", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("I say", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("you there", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("excuse me", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("ahem", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("attention", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("everyone", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("folks", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("over here", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    f("listen up", Kind::AttentionGetter, Does::Discourse(Discourse::Attend)),
    // Surprise
    f("wow", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("oh", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("oh my", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("oh my god", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("oh my goodness", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("goodness", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("gosh", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("whoa", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("you're kidding", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("you're joking", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("get out", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("no kidding", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("well I never", Kind::Surprise, Does::Act(Act::Exclaim)),
    f("good grief", Kind::Surprise, Does::Act(Act::Exclaim)),
    // Sympathy
    f("oh no", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("that's too bad", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("what a shame", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("bad luck", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("hard luck", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("poor you", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("that must be hard", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("I feel for you", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("my condolences", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("I'm sorry to hear that", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("I'm sorry for your loss", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("that's terrible", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("how awful", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("hang in there", Kind::Sympathy, Does::Act(Act::Comfort)),
    f("get well soon", Kind::Sympathy, Does::Act(Act::Comfort)),
    // Politeness
    f("pardon me", Kind::Politeness, Does::Register(Register::Polite)),
    f("if I may", Kind::Politeness, Does::Register(Register::Polite)),
    f("with respect", Kind::Politeness, Does::Register(Register::Polite)),
    f("no offence", Kind::Politeness, Does::Register(Register::Polite)),
    f("with your permission", Kind::Politeness, Does::Register(Register::Polite)),
    f("if you please", Kind::Politeness, Does::Register(Register::Polite)),
    f("you're welcome", Kind::Politeness, Does::Register(Register::Polite)),
    f("my pleasure", Kind::Politeness, Does::Register(Register::Polite)),
    f("don't mention it", Kind::Politeness, Does::Register(Register::Polite)),
    f("not at all", Kind::Politeness, Does::Register(Register::Polite)),
    f("no problem", Kind::Politeness, Does::Register(Register::Polite)),
    f("bless you", Kind::Politeness, Does::Register(Register::Warm)),
    f("happy birthday", Kind::Politeness, Does::Register(Register::Warm)),
    f("many happy returns", Kind::Politeness, Does::Register(Register::Warm)),
    f("merry christmas", Kind::Politeness, Does::Register(Register::Warm)),
    f("happy new year", Kind::Politeness, Does::Register(Register::Warm)),
    // Compliment
    f("well done", Kind::Compliment, Does::Act(Act::Praise)),
    f("congratulations", Kind::Compliment, Does::Act(Act::Praise)),
    f("congrats", Kind::Compliment, Does::Act(Act::Praise)),
    f("good job", Kind::Compliment, Does::Act(Act::Praise)),
    f("nice one", Kind::Compliment, Does::Act(Act::Praise)),
    f("great job", Kind::Compliment, Does::Act(Act::Praise)),
    f("good work", Kind::Compliment, Does::Act(Act::Praise)),
    f("that's brilliant", Kind::Compliment, Does::Act(Act::Praise)),
    f("nicely done", Kind::Compliment, Does::Act(Act::Praise)),
    f("you did well", Kind::Compliment, Does::Act(Act::Praise)),
    f("I'm impressed", Kind::Compliment, Does::Act(Act::Praise)),
    f("bravo", Kind::Compliment, Does::Act(Act::Praise)),
    f("kudos", Kind::Compliment, Does::Act(Act::Praise)),
    f("good for you", Kind::Compliment, Does::Act(Act::Praise)),
];

/// The formula of a text, if the table has one: case-insensitive, with a final mark ("!", "?",
/// ",", ".") and extra spacing ignored, and a curly apostrophe read as a straight one.
pub fn formula(text: &str) -> Option<&'static Formula> {
    let want = key(text);
    TABLE.iter().find(|f| key(f.text) == want)
}

/// Every reading of the table, in table order.
pub fn readings() -> impl Iterator<Item = &'static Formula> {
    TABLE.iter()
}

fn key(text: &str) -> String {
    let plain: String = text.chars().map(|c| if c == '\u{2019}' { '\'' } else { c }).collect();
    let trimmed = plain.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | '!' | '?' | ';' | ':'));
    trimmed.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_legend(d: Does) -> bool {
        match d {
            Does::Act(a) => Act::ALL.contains(&a),
            Does::Certainty(c) => Certainty::ALL.contains(&c),
            // The registers, operators and discourse functions are closed enums: a row can name
            // only those, so the type is the check.
            Does::Register(_) | Does::Operator(_) | Does::Discourse(_) => true,
        }
    }

    #[test]
    fn the_table_has_about_three_hundred_entries() {
        assert!((280..=340).contains(&TABLE.len()), "{}", TABLE.len());
    }

    #[test]
    fn every_entry_has_a_reading_in_the_legend() {
        for r in readings() {
            assert!(is_legend(r.does), "{} has no reading in the legend", r.text);
            assert!(!r.text.is_empty(), "an empty entry");
        }
    }

    #[test]
    fn no_text_is_listed_twice() {
        let mut keys: Vec<String> = TABLE.iter().map(|f| key(f.text)).collect();
        keys.sort();
        for pair in keys.windows(2) {
            assert_ne!(pair[0], pair[1], "duplicate formula");
        }
    }

    #[test]
    fn there_are_at_least_fifteen_kinds_of_eight_entries_each() {
        let kinds = Kind::ALL.iter().filter(|k| TABLE.iter().filter(|f| f.kind == **k).count() >= 8).count();
        assert!(kinds >= 15, "{kinds} kinds with eight entries");
        for k in Kind::ALL {
            let n = TABLE.iter().filter(|f| f.kind == k).count();
            assert!(n >= 8, "{k:?} has {n} entries");
        }
    }

    #[test]
    fn variants_are_entries_of_their_own() {
        for text in ["thanks", "thank you", "thanks a lot", "many thanks"] {
            let f = formula(text).unwrap_or_else(|| panic!("{text} is missing"));
            assert_eq!(f.kind, Kind::Thanks);
        }
    }

    #[test]
    fn thank_you_with_a_mark_gives_thanks() {
        let f = formula("thank you!").unwrap();
        assert_eq!(f.kind, Kind::Thanks);
        assert_eq!(f.does, Does::Act(Act::Thank));
    }

    #[test]
    fn by_the_way_gives_a_topic_shift() {
        let f = formula("By the way").unwrap();
        assert_eq!(f.kind, Kind::TopicShift);
        assert_eq!(f.does, Does::Discourse(Discourse::Shift));
    }

    #[test]
    fn im_afraid_gives_a_hedge() {
        let f = formula("I'm afraid").unwrap();
        assert_eq!(f.kind, Kind::Hedge);
        assert_eq!(f.does, Does::Certainty(Certainty::Think));
    }

    #[test]
    fn well_with_a_comma_gives_hesitation() {
        let f = formula("well,").unwrap();
        assert_eq!(f.kind, Kind::Hesitation);
        assert_eq!(f.does, Does::Discourse(Discourse::Hesitate));
    }

    #[test]
    fn please_is_a_softener_in_the_polite_register() {
        let f = formula("please").unwrap();
        assert_eq!(f.kind, Kind::Softener);
        assert_eq!(f.does, Does::Register(Register::Polite));
    }

    #[test]
    fn because_is_the_operator_of_cause() {
        let f = formula("because").unwrap();
        assert_eq!(f.kind, Kind::Cause);
        assert_eq!(f.does, Does::Operator(Op::Because));
    }

    #[test]
    fn the_other_examples_read_as_their_kinds() {
        let cases: [(&str, Kind); 8] = [
            ("hello", Kind::Greeting),
            ("goodbye", Kind::Farewell),
            ("sorry", Kind::Apology),
            ("however", Kind::Contrast),
            ("therefore", Kind::Conclusion),
            ("no", Kind::Refusal),
            ("oh no", Kind::Sympathy),
            ("hey", Kind::AttentionGetter),
        ];
        for (text, kind) in cases {
            assert_eq!(formula(text).map(|f| f.kind), Some(kind), "{text}");
        }
    }

    #[test]
    fn lookup_ignores_case_and_spacing_and_misses_what_is_not_listed() {
        assert_eq!(formula("  HELLO  ").map(|f| f.kind), Some(Kind::Greeting));
        assert_eq!(formula("thank  you").map(|f| f.kind), Some(Kind::Thanks));
        assert!(formula("the quick brown fox").is_none());
        assert!(formula("").is_none());
    }
}
