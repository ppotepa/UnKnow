//! Valency: the complements a verb takes, by pattern, and the MCL role each one fills.
//!
//! Each pattern lists the complements after the verb in order, and for each the role it fills; the
//! subject is the agent unless the class says otherwise ("be" and "cost" take the theme as subject).
//! A particle fills the role of the object it goes with ("give away the bread": the theme).

use crate::mcl::Role;

/// A complement of a verb.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comp {
    /// A noun phrase: the object.
    Np,
    /// A second noun phrase: "give her bread".
    Np2,
    PpTo,
    PpFor,
    PpAbout,
    PpFrom,
    PpWith,
    PpAgainst,
    PpAlongside,
    PpAt,
    PpIn,
    PpOn,
    /// A that-clause.
    That,
    /// A question clause.
    Wh,
    /// "to" and the base form.
    ToInf,
    /// The "-ing" form.
    Ing,
    /// The base form alone.
    BareInf,
    /// An adjective.
    Adj,
    /// A particle: "away", "up".
    Particle(&'static str),
}

/// One way a verb is used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pattern {
    pub comps: &'static [Comp],
    /// The role each complement fills, in order.
    pub roles: &'static [Role],
    pub example: &'static str,
}

/// The classes of verbs that share constructions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VerbClass {
    Transfer,
    Motion,
    Communication,
    Cognition,
    Perception,
    Creation,
    Change,
    Possession,
    Emotion,
    Consumption,
    Contact,
    Labour,
    Social,
    Stative,
}

/// The patterns of a verb.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Valency {
    pub lemma: &'static str,
    pub class: VerbClass,
    pub patterns: &'static [Pattern],
}

/// The verbs that have a valency.
pub const VALENCY: [Valency; 298] = [
    Valency { lemma: "give", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "I give her bread." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "I give bread to her." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I give bread." },
        Pattern { comps: &[Comp::Particle("away"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "I give away the bread." },
    ] },
    Valency { lemma: "lend", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "She lends him an axe." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "She lends an axe to him." },
    ] },
    Valency { lemma: "sell", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He sells bread." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "He sells bread to the guard." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Amount], example: "He sells bread for two coins." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "He sells her bread." },
    ] },
    Valency { lemma: "pay", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Amount], example: "I pay five coins." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Amount], example: "I pay him five coins." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Purpose], example: "I pay for the bread." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Amount, Role::Recipient], example: "I pay five coins to the baker." },
    ] },
    Valency { lemma: "offer", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "He offers her a seat." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "He offers a seat to her." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He offers help." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Amount], example: "He offers bread for two coins." },
    ] },
    Valency { lemma: "bring", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She brings water." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Goal], example: "She brings water to the inn." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "She brings him water." },
    ] },
    Valency { lemma: "send", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They send a letter." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "They send a letter to the mayor." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "They send him a letter." },
    ] },
    Valency { lemma: "hand", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "She hands him the key." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "She hands the key to him." },
    ] },
    Valency { lemma: "pass", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "He passes her the salt." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "He passes the salt to her." },
    ] },
    Valency { lemma: "show", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I show the way." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "I show the road to him." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "I show him the road." },
    ] },
    Valency { lemma: "teach", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She teaches smithing." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "She teaches him smithing." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "She teaches smithing to the boy." },
    ] },
    Valency { lemma: "donate", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "They donate bread to the poor." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They donate coins." },
    ] },
    Valency { lemma: "deliver", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He delivers the bread." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "He delivers the bread to the inn." },
    ] },
    Valency { lemma: "return", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I return the key." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "I return the key to her." },
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "He returns to the farm." },
        Pattern { comps: &[], roles: &[], example: "He returns." },
    ] },
    Valency { lemma: "grant", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "The mayor grants him leave." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "The mayor grants leave to him." },
    ] },
    Valency { lemma: "owe", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "I owe him a coin." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "I owe a coin to him." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I owe money." },
    ] },
    Valency { lemma: "take", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I take the bread." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "I take bread from the shelf." },
        Pattern { comps: &[Comp::Particle("up"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "I take up the axe." },
        Pattern { comps: &[Comp::Particle("away"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "I take away the bowl." },
    ] },
    Valency { lemma: "get", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I get bread." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "I get bread from her." },
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "I get angry." },
    ] },
    Valency { lemma: "borrow", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I borrow an axe." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "I borrow an axe from him." },
    ] },
    Valency { lemma: "buy", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I buy bread." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "I buy bread from the baker." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Amount], example: "I buy bread for two coins." },
    ] },
    Valency { lemma: "steal", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He steals bread." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "He steals bread from the shop." },
    ] },
    Valency { lemma: "trade", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Theme], example: "We trade fish for bread." },
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Recipient], example: "We trade with the farmer." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Recipient], example: "We trade bread with the farmer." },
    ] },
    Valency { lemma: "exchange", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Theme], example: "He exchanges coins for bread." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Recipient], example: "He exchanges news with her." },
    ] },
    Valency { lemma: "share", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We share the bread." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Recipient], example: "We share the bread with them." },
    ] },
    Valency { lemma: "collect", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She collects wood." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "She collects rent from him." },
    ] },
    Valency { lemma: "receive", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He receives a letter." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "He receives a letter from her." },
    ] },
    Valency { lemma: "accept", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I accept the offer." },
        Pattern { comps: &[Comp::That], roles: &[Role::Theme], example: "I accept that he is right." },
    ] },
    Valency { lemma: "refuse", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She refuses the offer." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Theme], example: "She refuses to pay." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "She refuses him help." },
    ] },
    Valency { lemma: "keep", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I keep the key." },
        Pattern { comps: &[Comp::Np, Comp::Adj], roles: &[Role::Theme, Role::Quality], example: "I keep the room clean." },
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Theme, Role::Place], example: "I keep the key in a box." },
    ] },
    Valency { lemma: "save", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We save coins." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Recipient], example: "We save bread for her." },
    ] },
    Valency { lemma: "spend", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Amount], example: "He spends five coins." },
        Pattern { comps: &[Comp::Np, Comp::PpOn], roles: &[Role::Amount, Role::Theme], example: "He spends five coins on bread." },
        Pattern { comps: &[Comp::Np, Comp::Ing], roles: &[Role::Amount, Role::Theme], example: "He spends the day working." },
    ] },
    Valency { lemma: "earn", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Amount], example: "She earns ten coins." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Amount, Role::Theme], example: "She earns ten coins for the work." },
    ] },
    Valency { lemma: "win", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They win the prize." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "They win the prize from us." },
    ] },
    Valency { lemma: "lose", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I lose the key." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "I lose the game to her." },
    ] },
    Valency { lemma: "hold", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He holds the rope." },
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Theme, Role::Place], example: "He holds the rope in his hand." },
    ] },
    Valency { lemma: "have", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I have a dog." },
    ] },
    Valency { lemma: "own", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She owns a farm." },
    ] },
    Valency { lemma: "rent", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We rent a room." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "We rent a room from him." },
    ] },
    Valency { lemma: "lack", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The town lacks water." },
    ] },
    Valency { lemma: "need", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I need bread." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Purpose], example: "I need to go." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Purpose], example: "I need bread for supper." },
    ] },
    Valency { lemma: "want", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I want bread." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I want to go." },
        Pattern { comps: &[Comp::Np, Comp::ToInf], roles: &[Role::Theme, Role::Topic], example: "I want him to go." },
    ] },
    Valency { lemma: "go", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "We go to town." },
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "We go from the farm." },
        Pattern { comps: &[Comp::Particle("away")], roles: &[Role::Goal], example: "We go away." },
        Pattern { comps: &[Comp::Particle("back")], roles: &[Role::Goal], example: "We go back." },
        Pattern { comps: &[], roles: &[], example: "We go." },
    ] },
    Valency { lemma: "come", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "They come to the inn." },
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "They come from the river." },
        Pattern { comps: &[Comp::Particle("back")], roles: &[Role::Goal], example: "They come back." },
        Pattern { comps: &[Comp::Particle("in")], roles: &[Role::Goal], example: "They come in." },
    ] },
    Valency { lemma: "walk", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "He walks to the shop." },
        Pattern { comps: &[], roles: &[], example: "He walks." },
    ] },
    Valency { lemma: "run", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "She runs to the river." },
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "She runs from the wolf." },
        Pattern { comps: &[], roles: &[], example: "She runs." },
    ] },
    Valency { lemma: "move", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "We move to the town." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We move the table." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Goal], example: "We move the table to the wall." },
    ] },
    Valency { lemma: "travel", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "They travel to the coast." },
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "They travel from the north." },
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Cause], example: "They travel with a guide." },
    ] },
    Valency { lemma: "climb", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Goal], example: "He climbs the hill." },
        Pattern { comps: &[Comp::Particle("up")], roles: &[Role::Goal], example: "He climbs up." },
        Pattern { comps: &[Comp::Particle("down")], roles: &[Role::Goal], example: "He climbs down." },
    ] },
    Valency { lemma: "jump", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[], roles: &[], example: "She jumps." },
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "She jumps from the roof." },
    ] },
    Valency { lemma: "enter", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Goal], example: "They enter the room." },
    ] },
    Valency { lemma: "visit", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Goal], example: "I visit my aunt." },
    ] },
    Valency { lemma: "follow", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The dog follows him." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Goal], example: "I follow her to the inn." },
    ] },
    Valency { lemma: "cross", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We cross the bridge." },
    ] },
    Valency { lemma: "carry", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She carries the basket." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Goal], example: "She carries the basket to the shop." },
    ] },
    Valency { lemma: "push", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He pushes the cart." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Goal], example: "He pushes the cart to the barn." },
        Pattern { comps: &[Comp::Particle("open"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "He pushes open the door." },
    ] },
    Valency { lemma: "pull", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She pulls the rope." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "She pulls the nail from the board." },
        Pattern { comps: &[Comp::Particle("out"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "She pulls out the weed." },
    ] },
    Valency { lemma: "drive", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He drives the cart." },
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "He drives to town." },
    ] },
    Valency { lemma: "ride", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She rides a horse." },
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "She rides to the town." },
    ] },
    Valency { lemma: "fly", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "Birds fly to the south." },
        Pattern { comps: &[], roles: &[], example: "Birds fly." },
    ] },
    Valency { lemma: "swim", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "They swim in the river." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Goal], example: "They swim the river." },
    ] },
    Valency { lemma: "fall", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "Apples fall from the tree." },
        Pattern { comps: &[Comp::Particle("down")], roles: &[Role::Goal], example: "Apples fall down." },
    ] },
    Valency { lemma: "turn", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "He turns to the door." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He turns the key." },
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "The milk turns sour." },
    ] },
    Valency { lemma: "wander", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "They wander in the woods." },
        Pattern { comps: &[], roles: &[], example: "They wander." },
    ] },
    Valency { lemma: "hurry", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "She hurries to the inn." },
        Pattern { comps: &[], roles: &[], example: "She hurries." },
    ] },
    Valency { lemma: "reach", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Goal], example: "We reach the town." },
    ] },
    Valency { lemma: "approach", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Goal], example: "He approaches the gate." },
    ] },
    Valency { lemma: "escape", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "They escape from the cell." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Source], example: "They escape the fire." },
    ] },
    Valency { lemma: "chase", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The dog chases the cat." },
    ] },
    Valency { lemma: "lead", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She leads the way." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Goal], example: "She leads him to the door." },
    ] },
    Valency { lemma: "sail", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Goal], example: "We sail to the island." },
        Pattern { comps: &[], roles: &[], example: "We sail." },
    ] },
    Valency { lemma: "arrive", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpAt], roles: &[Role::Goal], example: "They arrive at the inn." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Goal], example: "They arrive in town." },
        Pattern { comps: &[], roles: &[], example: "They arrive." },
    ] },
    Valency { lemma: "leave", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Source], example: "I leave the town." },
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "I leave from the gate." },
        Pattern { comps: &[], roles: &[], example: "I leave." },
    ] },
    Valency { lemma: "stay", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "We stay in the inn." },
        Pattern { comps: &[Comp::PpAt], roles: &[Role::Place], example: "We stay at the farm." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Time], example: "We stay for a week." },
    ] },
    Valency { lemma: "live", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "They live in the town." },
        Pattern { comps: &[Comp::PpOn], roles: &[Role::Place], example: "They live on a farm." },
    ] },
    Valency { lemma: "stand", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "He stands in the door." },
        Pattern { comps: &[Comp::PpOn], roles: &[Role::Place], example: "He stands on the bridge." },
    ] },
    Valency { lemma: "sit", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpOn], roles: &[Role::Place], example: "She sits on the bench." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "She sits in the chair." },
        Pattern { comps: &[Comp::Particle("down")], roles: &[Role::Place], example: "She sits down." },
    ] },
    Valency { lemma: "lie", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "He lies to her." },
        Pattern { comps: &[Comp::PpTo, Comp::PpAbout], roles: &[Role::Recipient, Role::Topic], example: "He lies to her about the coins." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "He lies about the price." },
    ] },
    Valency { lemma: "be", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "He is ready." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "He is in the shop." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Quality], example: "She is a baker." },
    ] },
    Valency { lemma: "seem", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "He seems tired." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "It seems that he is late." },
    ] },
    Valency { lemma: "belong", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "The axe belongs to him." },
    ] },
    Valency { lemma: "remain", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "He remains calm." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "He remains in the town." },
    ] },
    Valency { lemma: "exist", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[], roles: &[], example: "Wolves exist." },
    ] },
    Valency { lemma: "contain", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The box contains coins." },
    ] },
    Valency { lemma: "cost", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Amount], example: "The bread costs two coins." },
    ] },
    Valency { lemma: "deserve", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He deserves a rest." },
    ] },
    Valency { lemma: "depend", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpOn], roles: &[Role::Cause], example: "It depends on the weather." },
    ] },
    Valency { lemma: "resemble", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He resembles his father." },
    ] },
    Valency { lemma: "matter", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "It matters to her." },
    ] },
    Valency { lemma: "know", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I know the baker." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I know that she is kind." },
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I know where he lives." },
    ] },
    Valency { lemma: "think", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I think that he is right." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "I think about the road." },
    ] },
    Valency { lemma: "understand", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I understand the plan." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I understand that he is late." },
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I understand why she left." },
    ] },
    Valency { lemma: "decide", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "They decide to stay." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "They decide that it is late." },
        Pattern { comps: &[Comp::PpOn], roles: &[Role::Topic], example: "They decide on a name." },
    ] },
    Valency { lemma: "forget", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I forget the name." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I forget to pay." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I forget that he came." },
    ] },
    Valency { lemma: "remember", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I remember her name." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I remember that he came." },
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I remember where it is." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Topic], example: "I remember paying." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I remember to pay." },
    ] },
    Valency { lemma: "believe", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I believe him." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I believe that he is honest." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Topic], example: "I believe in him." },
    ] },
    Valency { lemma: "guess", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I guess that she is late." },
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I guess who it is." },
    ] },
    Valency { lemma: "wonder", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I wonder why he left." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "I wonder about her." },
    ] },
    Valency { lemma: "doubt", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I doubt the story." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I doubt that he knows." },
    ] },
    Valency { lemma: "imagine", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I imagine a house." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I imagine that he is tired." },
    ] },
    Valency { lemma: "hope", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I hope that she comes." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I hope to go." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Topic], example: "I hope for rain." },
    ] },
    Valency { lemma: "expect", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I expect rain." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I expect that he is late." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I expect to win." },
    ] },
    Valency { lemma: "plan", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "We plan a feast." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "We plan to build a bridge." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Topic], example: "We plan for the winter." },
    ] },
    Valency { lemma: "realise", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I realise that he is gone." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I realise the danger." },
    ] },
    Valency { lemma: "consider", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "She considers the offer." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Topic], example: "She considers leaving." },
    ] },
    Valency { lemma: "recognise", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I recognise him." },
    ] },
    Valency { lemma: "notice", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I notice the smoke." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I notice that he is gone." },
    ] },
    Valency { lemma: "suppose", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I suppose that he is right." },
    ] },
    Valency { lemma: "trust", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I trust him." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Topic], example: "I trust in her." },
    ] },
    Valency { lemma: "mean", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I mean the red one." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I mean that he is wrong." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I mean to help." },
    ] },
    Valency { lemma: "learn", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I learn a trade." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Topic, Role::Source], example: "I learn a trade from her." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I learn to read." },
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I learn how it works." },
    ] },
    Valency { lemma: "study", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "She studies the map." },
        Pattern { comps: &[], roles: &[], example: "She studies." },
    ] },
    Valency { lemma: "see", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I see the road." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I see that he is tired." },
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I see where it is." },
    ] },
    Valency { lemma: "look", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::PpAt], roles: &[Role::Theme], example: "I look at the sky." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Theme], example: "I look for the key." },
        Pattern { comps: &[Comp::Particle("up"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "I look up the word." },
        Pattern { comps: &[Comp::Particle("around")], roles: &[Role::Place], example: "He looks around." },
    ] },
    Valency { lemma: "watch", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We watch the fire." },
        Pattern { comps: &[Comp::Np, Comp::BareInf], roles: &[Role::Theme, Role::Topic], example: "We watch him leave." },
    ] },
    Valency { lemma: "hear", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I hear a bell." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I hear that he left." },
        Pattern { comps: &[Comp::Np, Comp::BareInf], roles: &[Role::Theme, Role::Topic], example: "I hear him sing." },
    ] },
    Valency { lemma: "listen", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Theme], example: "We listen to the bell." },
    ] },
    Valency { lemma: "smell", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I smell smoke." },
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "The bread smells good." },
    ] },
    Valency { lemma: "taste", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I taste the soup." },
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "The soup tastes salty." },
    ] },
    Valency { lemma: "feel", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "I feel tired." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Quality], example: "I feel the heat." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I feel that he is near." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Patient], example: "I feel for her." },
    ] },
    Valency { lemma: "appear", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "He appears calm." },
        Pattern { comps: &[], roles: &[], example: "A light appears." },
    ] },
    Valency { lemma: "sound", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "That sounds good." },
    ] },
    Valency { lemma: "tell", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Topic], example: "I tell her the news." },
        Pattern { comps: &[Comp::Np, Comp::That], roles: &[Role::Recipient, Role::Topic], example: "I tell her that it is late." },
        Pattern { comps: &[Comp::Np, Comp::PpAbout], roles: &[Role::Recipient, Role::Topic], example: "I tell her about the war." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Topic, Role::Recipient], example: "I tell the story to him." },
    ] },
    Valency { lemma: "say", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I say that it is late." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I say a word." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Topic, Role::Recipient], example: "I say a word to her." },
    ] },
    Valency { lemma: "ask", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Topic], example: "I ask him a question." },
        Pattern { comps: &[Comp::Np, Comp::Wh], roles: &[Role::Recipient, Role::Topic], example: "I ask him where it is." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Topic], example: "I ask for bread." },
        Pattern { comps: &[Comp::Np, Comp::PpAbout], roles: &[Role::Recipient, Role::Topic], example: "I ask her about the road." },
    ] },
    Valency { lemma: "speak", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "He speaks to her." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "He speaks about the war." },
        Pattern { comps: &[], roles: &[], example: "He speaks." },
    ] },
    Valency { lemma: "talk", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "We talk to the mayor." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "We talk about the winter." },
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Recipient], example: "We talk with him." },
    ] },
    Valency { lemma: "call", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I call the guard." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Patient, Role::Quality], example: "They call him a fool." },
        Pattern { comps: &[Comp::Particle("out")], roles: &[Role::Place], example: "They call out." },
    ] },
    Valency { lemma: "shout", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpAt], roles: &[Role::Recipient], example: "She shouts at him." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "She shouts that he must stop." },
    ] },
    Valency { lemma: "whisper", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "He whispers to her." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "He whispers that it is late." },
    ] },
    Valency { lemma: "answer", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I answer the question." },
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "I answer to the mayor." },
    ] },
    Valency { lemma: "reply", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "I reply to the letter." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I reply that it is late." },
    ] },
    Valency { lemma: "explain", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I explain the rule." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Topic, Role::Recipient], example: "I explain the rule to him." },
        Pattern { comps: &[Comp::Wh], roles: &[Role::Topic], example: "I explain how it works." },
    ] },
    Valency { lemma: "describe", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "She describes the road." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Topic, Role::Recipient], example: "She describes the road to him." },
    ] },
    Valency { lemma: "warn", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Recipient], example: "I warn the villagers." },
        Pattern { comps: &[Comp::Np, Comp::PpAbout], roles: &[Role::Recipient, Role::Topic], example: "I warn them about the wolf." },
        Pattern { comps: &[Comp::Np, Comp::That], roles: &[Role::Recipient, Role::Topic], example: "I warn them that it is late." },
    ] },
    Valency { lemma: "invite", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Recipient], example: "We invite the neighbours." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Recipient, Role::Goal], example: "We invite them to the feast." },
        Pattern { comps: &[Comp::Np, Comp::ToInf], roles: &[Role::Recipient, Role::Topic], example: "We invite him to join." },
    ] },
    Valency { lemma: "thank", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Recipient], example: "I thank the cook." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Recipient, Role::Topic], example: "I thank him for the bread." },
    ] },
    Valency { lemma: "greet", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Recipient], example: "She greets the guard." },
    ] },
    Valency { lemma: "introduce", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He introduces the plan." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "He introduces his friend to her." },
    ] },
    Valency { lemma: "mention", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I mention the price." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I mention that it is late." },
    ] },
    Valency { lemma: "announce", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "The mayor announces the feast." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "The mayor announces that the bridge is closed." },
    ] },
    Valency { lemma: "report", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "The guard reports the fire." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Topic, Role::Recipient], example: "The guard reports the fire to the mayor." },
    ] },
    Valency { lemma: "argue", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Recipient], example: "They argue with him." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "They argue about the price." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "They argue that it is unfair." },
    ] },
    Valency { lemma: "agree", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Recipient], example: "I agree with her." },
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Topic], example: "I agree to the plan." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I agree that it is fair." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I agree to pay." },
    ] },
    Valency { lemma: "complain", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "He complains about the noise." },
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Recipient], example: "He complains to the mayor." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "He complains that it is cold." },
    ] },
    Valency { lemma: "suggest", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "I suggest a plan." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I suggest that we wait." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Topic], example: "I suggest waiting." },
    ] },
    Valency { lemma: "discuss", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "We discuss the plan." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Topic, Role::Recipient], example: "We discuss the plan with her." },
    ] },
    Valency { lemma: "swear", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I swear that it is true." },
        Pattern { comps: &[Comp::PpTo], roles: &[Role::Topic], example: "I swear to tell the truth." },
    ] },
    Valency { lemma: "praise", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "She praises the cook." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Patient, Role::Topic], example: "She praises him for the work." },
    ] },
    Valency { lemma: "blame", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "They blame the guard." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Patient, Role::Topic], example: "They blame him for the fire." },
    ] },
    Valency { lemma: "order", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He orders bread." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Recipient, Role::Topic], example: "He orders him to leave." },
    ] },
    Valency { lemma: "beg", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Recipient, Role::Topic], example: "He begs her for bread." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Topic], example: "He begs for bread." },
    ] },
    Valency { lemma: "cry", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[], roles: &[], example: "The child cries." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Cause], example: "She cries about the loss." },
    ] },
    Valency { lemma: "sing", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They sing a song." },
        Pattern { comps: &[], roles: &[], example: "They sing." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "They sing a song to her." },
    ] },
    Valency { lemma: "read", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I read the letter." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "I read the letter to her." },
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "I read about the war." },
    ] },
    Valency { lemma: "write", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I write a letter." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "I write a letter to her." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "I write her a letter." },
    ] },
    Valency { lemma: "name", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Patient, Role::Quality], example: "They name him Tom." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They name the price." },
    ] },
    Valency { lemma: "promise", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Topic], example: "I promise her bread." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I promise to come." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I promise that I will come." },
        Pattern { comps: &[Comp::Np, Comp::ToInf], roles: &[Role::Recipient, Role::Topic], example: "I promise her to come." },
    ] },
    Valency { lemma: "help", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Recipient], example: "I help him." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Recipient, Role::Topic], example: "I help him with the work." },
        Pattern { comps: &[Comp::Np, Comp::BareInf], roles: &[Role::Recipient, Role::Topic], example: "I help him carry it." },
        Pattern { comps: &[Comp::BareInf], roles: &[Role::Topic], example: "I help build the wall." },
    ] },
    Valency { lemma: "work", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "He works in the field." },
        Pattern { comps: &[Comp::PpAt], roles: &[Role::Place], example: "He works at the mill." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He works the land." },
    ] },
    Valency { lemma: "build", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They build a bridge." },
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Theme, Role::Place], example: "They build a house in the field." },
    ] },
    Valency { lemma: "make", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I make bread." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "I make a bowl from clay." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Instrument], example: "I make a bowl with my hands." },
    ] },
    Valency { lemma: "create", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He creates a song." },
    ] },
    Valency { lemma: "draw", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She draws a map." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Instrument], example: "She draws a line with a stick." },
    ] },
    Valency { lemma: "paint", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He paints the door." },
        Pattern { comps: &[Comp::Np, Comp::Adj], roles: &[Role::Theme, Role::Quality], example: "He paints the door red." },
    ] },
    Valency { lemma: "bake", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She bakes bread." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Recipient], example: "She bakes bread for him." },
    ] },
    Valency { lemma: "brew", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He brews ale." },
    ] },
    Valency { lemma: "cook", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She cooks the soup." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Recipient], example: "She cooks a meal for him." },
    ] },
    Valency { lemma: "sew", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She sews a coat." },
    ] },
    Valency { lemma: "weave", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She weaves cloth." },
    ] },
    Valency { lemma: "carve", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He carves a spoon." },
        Pattern { comps: &[Comp::Np, Comp::PpFrom], roles: &[Role::Theme, Role::Source], example: "He carves a spoon from wood." },
    ] },
    Valency { lemma: "mend", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He mends the roof." },
    ] },
    Valency { lemma: "fix", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He fixes the door." },
    ] },
    Valency { lemma: "repair", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They repair the bridge." },
    ] },
    Valency { lemma: "print", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She prints the page." },
    ] },
    Valency { lemma: "plant", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They plant wheat." },
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Theme, Role::Place], example: "They plant wheat in the field." },
    ] },
    Valency { lemma: "dig", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He digs a hole." },
        Pattern { comps: &[], roles: &[], example: "He digs." },
    ] },
    Valency { lemma: "grow", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They grow wheat." },
        Pattern { comps: &[Comp::Adj], roles: &[Role::Quality], example: "The tree grows tall." },
        Pattern { comps: &[], roles: &[], example: "The tree grows." },
    ] },
    Valency { lemma: "break", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He breaks the cup." },
        Pattern { comps: &[], roles: &[], example: "The cup breaks." },
    ] },
    Valency { lemma: "burn", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They burn the wood." },
        Pattern { comps: &[], roles: &[], example: "The wood burns." },
    ] },
    Valency { lemma: "change", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I change the plan." },
        Pattern { comps: &[], roles: &[], example: "The weather changes." },
    ] },
    Valency { lemma: "close", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She closes the door." },
        Pattern { comps: &[], roles: &[], example: "The door closes." },
    ] },
    Valency { lemma: "do", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I do the work." },
    ] },
    Valency { lemma: "open", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She opens the door." },
        Pattern { comps: &[], roles: &[], example: "The door opens." },
    ] },
    Valency { lemma: "fill", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He fills the bowl." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Instrument], example: "He fills the bowl with water." },
    ] },
    Valency { lemma: "empty", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She empties the bag." },
    ] },
    Valency { lemma: "heal", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The priest heals him." },
        Pattern { comps: &[], roles: &[], example: "The wound heals." },
    ] },
    Valency { lemma: "melt", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[], roles: &[], example: "The ice melts." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The sun melts the ice." },
    ] },
    Valency { lemma: "raise", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They raise the beam." },
    ] },
    Valency { lemma: "rise", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[], roles: &[], example: "The sun rises." },
    ] },
    Valency { lemma: "wash", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She washes the bowl." },
    ] },
    Valency { lemma: "clean", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He cleans the room." },
    ] },
    Valency { lemma: "dry", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She dries the cloth." },
        Pattern { comps: &[], roles: &[], example: "The cloth dries." },
    ] },
    Valency { lemma: "freeze", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[], roles: &[], example: "The river freezes." },
    ] },
    Valency { lemma: "shut", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He shuts the gate." },
    ] },
    Valency { lemma: "spoil", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The rain spoils the hay." },
        Pattern { comps: &[], roles: &[], example: "The milk spoils." },
    ] },
    Valency { lemma: "tear", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He tears the cloth." },
    ] },
    Valency { lemma: "wake", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[], roles: &[], example: "I wake early." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The bell wakes him." },
    ] },
    Valency { lemma: "improve", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We improve the road." },
        Pattern { comps: &[], roles: &[], example: "The road improves." },
    ] },
    Valency { lemma: "cut", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I cut the rope." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Instrument], example: "I cut wood with an axe." },
        Pattern { comps: &[Comp::Particle("down"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "I cut down the tree." },
    ] },
    Valency { lemma: "chop", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He chops wood." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Instrument], example: "He chops wood with an axe." },
    ] },
    Valency { lemma: "saw", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He saws the plank." },
    ] },
    Valency { lemma: "hit", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "He hits the nail." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Patient, Role::Instrument], example: "He hits the nail with a hammer." },
    ] },
    Valency { lemma: "touch", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "She touches the wall." },
    ] },
    Valency { lemma: "kick", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "He kicks the ball." },
    ] },
    Valency { lemma: "throw", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He throws the stone." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Recipient], example: "He throws the ball to her." },
        Pattern { comps: &[Comp::Np, Comp::PpAt], roles: &[Role::Theme, Role::Goal], example: "He throws a stone at the bird." },
    ] },
    Valency { lemma: "catch", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She catches the ball." },
    ] },
    Valency { lemma: "press", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He presses the button." },
    ] },
    Valency { lemma: "wipe", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She wipes the table." },
    ] },
    Valency { lemma: "rub", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He rubs the stain." },
    ] },
    Valency { lemma: "hang", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She hangs the coat." },
        Pattern { comps: &[Comp::Np, Comp::PpOn], roles: &[Role::Theme, Role::Place], example: "She hangs the coat on the wall." },
    ] },
    Valency { lemma: "cover", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He covers the pot." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Instrument], example: "He covers the pot with a cloth." },
    ] },
    Valency { lemma: "pick", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She picks an apple." },
        Pattern { comps: &[Comp::Particle("up"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "She picks up the bag." },
    ] },
    Valency { lemma: "lift", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He lifts the sack." },
    ] },
    Valency { lemma: "drop", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She drops the cup." },
    ] },
    Valency { lemma: "tie", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He ties the rope." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Theme, Role::Goal], example: "He ties the rope to the post." },
    ] },
    Valency { lemma: "fasten", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She fastens the belt." },
    ] },
    Valency { lemma: "put", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Theme, Role::Place], example: "I put the bread in the bag." },
        Pattern { comps: &[Comp::Np, Comp::PpOn], roles: &[Role::Theme, Role::Place], example: "I put the cup on the table." },
        Pattern { comps: &[Comp::Particle("down"), Comp::Np], roles: &[Role::Theme, Role::Theme], example: "I put down the sack." },
    ] },
    Valency { lemma: "set", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::PpOn], roles: &[Role::Theme, Role::Place], example: "She sets the bowl on the table." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She sets the table." },
    ] },
    Valency { lemma: "shake", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He shakes the tree." },
        Pattern { comps: &[], roles: &[], example: "The ground shakes." },
    ] },
    Valency { lemma: "find", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I find the key." },
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Theme, Role::Place], example: "I find bread in the shop." },
        Pattern { comps: &[Comp::That], roles: &[Role::Theme], example: "I find that it is cold." },
    ] },
    Valency { lemma: "use", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I use the axe." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Theme, Role::Purpose], example: "I use the axe for wood." },
    ] },
    Valency { lemma: "eat", class: VerbClass::Consumption, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I eat bread." },
        Pattern { comps: &[], roles: &[], example: "I eat." },
    ] },
    Valency { lemma: "drink", class: VerbClass::Consumption, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I drink water." },
        Pattern { comps: &[], roles: &[], example: "I drink." },
    ] },
    Valency { lemma: "feed", class: VerbClass::Consumption, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "She feeds the dog." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Patient, Role::Theme], example: "She feeds the dog bread." },
    ] },
    Valency { lemma: "swallow", class: VerbClass::Consumption, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He swallows the pill." },
    ] },
    Valency { lemma: "sleep", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "We sleep in the barn." },
        Pattern { comps: &[Comp::PpOn], roles: &[Role::Place], example: "We sleep on the floor." },
        Pattern { comps: &[], roles: &[], example: "We sleep." },
    ] },
    Valency { lemma: "rest", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[], roles: &[], example: "We rest." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "We rest in the shade." },
    ] },
    Valency { lemma: "love", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I love her." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I love to sing." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Topic], example: "I love singing." },
    ] },
    Valency { lemma: "like", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I like bread." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I like to read." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Topic], example: "I like reading." },
    ] },
    Valency { lemma: "hate", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I hate the cold." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Topic], example: "I hate waiting." },
    ] },
    Valency { lemma: "enjoy", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I enjoy the feast." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Topic], example: "I enjoy working." },
    ] },
    Valency { lemma: "fear", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "We fear the wolf." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "We fear that he is lost." },
    ] },
    Valency { lemma: "miss", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I miss her." },
    ] },
    Valency { lemma: "worry", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "I worry about him." },
        Pattern { comps: &[Comp::That], roles: &[Role::Topic], example: "I worry that he is lost." },
    ] },
    Valency { lemma: "please", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "The gift pleases her." },
    ] },
    Valency { lemma: "surprise", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "The news surprises him." },
    ] },
    Valency { lemma: "admire", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I admire her." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Patient, Role::Topic], example: "I admire her for her work." },
    ] },
    Valency { lemma: "envy", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I envy him." },
    ] },
    Valency { lemma: "laugh", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::PpAt], roles: &[Role::Cause], example: "They laugh at him." },
        Pattern { comps: &[], roles: &[], example: "They laugh." },
    ] },
    Valency { lemma: "smile", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::PpAt], roles: &[Role::Recipient], example: "She smiles at him." },
        Pattern { comps: &[], roles: &[], example: "She smiles." },
    ] },
    Valency { lemma: "kiss", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "She kisses him." },
    ] },
    Valency { lemma: "hug", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "She hugs him." },
    ] },
    Valency { lemma: "marry", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "He marries her." },
    ] },
    Valency { lemma: "join", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I join the guild." },
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Patient, Role::Theme], example: "I join him in the song." },
    ] },
    Valency { lemma: "meet", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "I meet the mayor." },
        Pattern { comps: &[Comp::Np, Comp::PpAt], roles: &[Role::Patient, Role::Place], example: "I meet him at the inn." },
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Patient], example: "I meet with the elders." },
    ] },
    Valency { lemma: "welcome", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "We welcome the guest." },
        Pattern { comps: &[Comp::Np, Comp::PpTo], roles: &[Role::Patient, Role::Goal], example: "We welcome him to the town." },
    ] },
    Valency { lemma: "forgive", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "She forgives him." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Patient, Role::Topic], example: "She forgives him for the lie." },
    ] },
    Valency { lemma: "punish", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "The mayor punishes the thief." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Patient, Role::Topic], example: "The mayor punishes him for the theft." },
    ] },
    Valency { lemma: "obey", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "They obey the mayor." },
    ] },
    Valency { lemma: "rule", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "The mayor rules the town." },
    ] },
    Valency { lemma: "vote", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Patient], example: "We vote for her." },
        Pattern { comps: &[], roles: &[], example: "We vote." },
    ] },
    Valency { lemma: "fight", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "He fights the wolf." },
        Pattern { comps: &[Comp::PpAlongside], roles: &[Role::Side], example: "I fought alongside John." },
        Pattern { comps: &[Comp::PpAgainst], roles: &[Role::Patient], example: "I fought against a wolf." },
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Patient], example: "He fights with his brother." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Purpose], example: "He fights for the town." },
    ] },
    Valency { lemma: "kill", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "He kills the wolf." },
    ] },
    Valency { lemma: "attack", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "The wolf attacks the sheep." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Patient, Role::Instrument], example: "He attacks the beast with a spear." },
    ] },
    Valency { lemma: "hunt", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "They hunt deer." },
        Pattern { comps: &[Comp::PpFor], roles: &[Role::Patient], example: "They hunt for food." },
    ] },
    Valency { lemma: "flee", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Source], example: "They flee the town." },
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "They flee from the fire." },
    ] },
    Valency { lemma: "insult", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "He insults the guard." },
    ] },
    Valency { lemma: "quarrel", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::PpWith], roles: &[Role::Patient], example: "They quarrel with him." },
        Pattern { comps: &[Comp::PpWith, Comp::PpAbout], roles: &[Role::Patient, Role::Topic], example: "They quarrel with him about the road." },
    ] },
    Valency { lemma: "frighten", class: VerbClass::Emotion, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "The noise frightens him." },
    ] },
    Valency { lemma: "ruin", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The rain ruins the crop." },
    ] },
    Valency { lemma: "store", class: VerbClass::Contact, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She stores the grain." },
        Pattern { comps: &[Comp::Np, Comp::PpIn], roles: &[Role::Theme, Role::Place], example: "She stores the grain in the barn." },
    ] },
    Valency { lemma: "examine", class: VerbClass::Perception, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He examines the wound." },
    ] },
    Valency { lemma: "post", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He posts the notice." },
        Pattern { comps: &[Comp::Np, Comp::PpOn], roles: &[Role::Theme, Role::Place], example: "He posts the notice on the wall." },
    ] },
    Valency { lemma: "avoid", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "They avoid the river." },
    ] },
    Valency { lemma: "shun", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "They shun the thief." },
    ] },
    Valency { lemma: "support", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Topic], example: "We support the plan." },
    ] },
    Valency { lemma: "trespass", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpOn], roles: &[Role::Place], example: "He trespasses on the farm." },
    ] },
    Valency { lemma: "farm", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He farms the land." },
        Pattern { comps: &[], roles: &[], example: "He farms." },
    ] },
    Valency { lemma: "fish", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[], roles: &[], example: "They fish." },
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "They fish in the river." },
    ] },
    Valency { lemma: "mine", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They mine iron." },
    ] },
    Valency { lemma: "hammer", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He hammers the nail." },
    ] },
    Valency { lemma: "sweep", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She sweeps the floor." },
    ] },
    Valency { lemma: "serve", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Recipient], example: "She serves the guests." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "She serves him soup." },
    ] },
    Valency { lemma: "guard", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He guards the gate." },
    ] },
    Valency { lemma: "harvest", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They harvest the wheat." },
    ] },
    Valency { lemma: "sow", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They sow the seed." },
    ] },
    Valency { lemma: "water", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She waters the plants." },
    ] },
    Valency { lemma: "load", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He loads the cart." },
        Pattern { comps: &[Comp::Np, Comp::PpWith], roles: &[Role::Theme, Role::Instrument], example: "He loads the cart with sacks." },
    ] },
    Valency { lemma: "hire", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "We hire a guard." },
        Pattern { comps: &[Comp::Np, Comp::PpFor], roles: &[Role::Patient, Role::Purpose], example: "We hire him for the harvest." },
    ] },
    Valency { lemma: "employ", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Patient], example: "The baker employs a boy." },
    ] },
    Valency { lemma: "fetch", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I fetch water." },
        Pattern { comps: &[Comp::Np, Comp::Np2], roles: &[Role::Recipient, Role::Theme], example: "I fetch him water." },
    ] },
    Valency { lemma: "lay", class: VerbClass::Labour, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He lays the stones." },
        Pattern { comps: &[Comp::Np, Comp::PpOn], roles: &[Role::Theme, Role::Place], example: "He lays the stones on the ground." },
    ] },
    Valency { lemma: "invent", class: VerbClass::Creation, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She invents a tool." },
    ] },
    Valency { lemma: "obtain", class: VerbClass::Possession, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He obtains a permit." },
    ] },
    Valency { lemma: "purchase", class: VerbClass::Transfer, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She purchases the land." },
    ] },
    Valency { lemma: "assist", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Recipient], example: "He assists the cook." },
    ] },
    Valency { lemma: "reside", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::PpIn], roles: &[Role::Place], example: "They reside in the town." },
    ] },
    Valency { lemma: "depart", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::PpFrom], roles: &[Role::Source], example: "They depart from the gate." },
        Pattern { comps: &[], roles: &[], example: "They depart." },
    ] },
    Valency { lemma: "inquire", class: VerbClass::Communication, patterns: &[
        Pattern { comps: &[Comp::PpAbout], roles: &[Role::Topic], example: "He inquires about the price." },
    ] },
    Valency { lemma: "require", class: VerbClass::Stative, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "The work requires care." },
    ] },
    Valency { lemma: "begin", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We begin the work." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Theme], example: "We begin to build." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Theme], example: "We begin building." },
    ] },
    Valency { lemma: "start", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We start the work." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Theme], example: "We start to build." },
        Pattern { comps: &[], roles: &[], example: "The feast starts." },
    ] },
    Valency { lemma: "finish", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "We finish the work." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Theme], example: "We finish building." },
    ] },
    Valency { lemma: "stop", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "He stops the cart." },
        Pattern { comps: &[Comp::Ing], roles: &[Role::Theme], example: "He stops talking." },
        Pattern { comps: &[], roles: &[], example: "The rain stops." },
    ] },
    Valency { lemma: "continue", class: VerbClass::Change, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "They continue the work." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Theme], example: "They continue to work." },
    ] },
    Valency { lemma: "try", class: VerbClass::Cognition, patterns: &[
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "I try the soup." },
        Pattern { comps: &[Comp::ToInf], roles: &[Role::Topic], example: "I try to help." },
    ] },
    Valency { lemma: "let", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::BareInf], roles: &[Role::Patient, Role::Topic], example: "She lets him go." },
    ] },
    Valency { lemma: "allow", class: VerbClass::Social, patterns: &[
        Pattern { comps: &[Comp::Np, Comp::ToInf], roles: &[Role::Patient, Role::Topic], example: "She allows him to go." },
        Pattern { comps: &[Comp::Np], roles: &[Role::Theme], example: "She allows the visit." },
    ] },
];

/// The valency of a verb, if it has one.
pub fn valency(lemma: &str) -> Option<&'static Valency> {
    VALENCY.iter().find(|v| v.lemma == lemma)
}
