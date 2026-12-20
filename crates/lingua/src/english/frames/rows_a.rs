//! The rows of the valency table (part 1 of 3).

use super::*;

pub(super) const ROWS: [Valency; 100] = [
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
];
