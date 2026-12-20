//! The rows of the valency table (part 3 of 3).

use super::*;

pub(super) const ROWS: [Valency; 98] = [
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
