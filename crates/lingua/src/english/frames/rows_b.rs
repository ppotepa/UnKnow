//! The rows of the valency table (part 2 of 3).

use super::*;

pub(super) const ROWS: [Valency; 100] = [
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
];
