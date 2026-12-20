//! The skeletons and the noun phrase and trade wording of the phrase book.

use super::*;

/// Skeletons for acts without a claim, lowest Wits first; `{a}` is the person
/// spoken about, `{s}` the speaker's name. Those with `{a}` are used only when
/// the frame has someone to speak about.
pub(super) fn skeletons(act: Act) -> &'static [&'static str] {
    use Act::*;
    match act {
        Greet => &["hello", "good day", "good day to you", "it is good to see you"],
        TakeLeave => &["bye", "goodbye", "I must be going", "I must take my leave of you"],
        Introduce => &["{s}", "I am {s}", "my name is {s}", "I do not think we have met; I am {s}",
            "know {a}?", "have you met {a}?", "have you made the acquaintance of {a}?"],
        Ask => &["news?", "what is the news?", "what news is there today?", "would you share the news with me?",
            "{a}?", "what of {a}?", "what do you know of {a}?", "would you tell me what you know of {a}?"],
        Tell => &["listen", "I have something to say", "I have something to tell you", "I think you should hear me out"],
        Confirm => &["yes", "indeed", "yes, you are right", "indeed, you are quite right"],
        Deny => &["no", "no, you are wrong", "no, you are mistaken", "I must say you are mistaken"],
        DontKnow => &["no idea", "I do not know", "I am afraid I cannot say", "I wish I could help, but I cannot say",
            "not {a}", "I do not know {a}", "I know nothing of {a}", "I am afraid I know nothing of {a}"],
        Gossip => &["hear anything?", "have you heard the talk?", "there is talk in the town", "there is talk about, if you care to hear it",
            "{a}, eh?", "have you heard about {a}?", "people are talking about {a}", "there is talk about {a}, if you care to hear it"],
        Warn => &["careful", "be careful", "take care, there is trouble about", "you would do well to be careful",
            "watch {a}", "be careful of {a}", "take care around {a}", "you would do well to be wary of {a}"],
        Vouch => &["trust me", "you can trust me", "you may rely on me", "I give you my word",
            "{a} is good", "you can rely on {a}", "I would vouch for {a} myself", "I will vouch for {a}, and gladly"],
        Request => &["help me", "could you help me?", "could you help me with something?", "I wonder whether you could help me"],
        Offer => &["need help?", "can I help you?", "may I be of help to you?", "is there anything I can do for you?"],
        Accept => &["yes", "very well", "all right, I accept", "I accept, and gladly"],
        Refuse => &["no", "I will not", "I am afraid I cannot", "I must refuse, and I am sorry for it"],
        Promise => &["I will", "I promise", "I promise you I will", "you have my word, and I will keep it"],
        Give => &["gladly", "I give gladly", "I give you what I can", "I give freely, and I ask nothing in return"],
        Thank => &["thanks", "thank you", "thank you very much", "I am truly grateful to you"],
        Praise => &["good", "well done", "you have done well", "you have done very well indeed",
            "good for {a}", "{a} is good", "{a} has done well", "{a} is much to be admired"],
        Tease => &["ha", "do you say so, now?", "you are a funny one", "well, you are a funny one, are you not?",
            "{a}, is it?", "ah, {a}, is it?", "and what would {a} say?", "I suppose {a} would laugh"],
        Insult => &["fool", "you are a fool", "you are a fool and a bore", "you are a tiresome fool, and I am done with you",
            "{a} is a fool", "{a} is a fool, and so are you", "{a} is a tiresome fool, as everyone knows"],
        Apologise => &["sorry", "I am sorry", "I am so sorry", "I am truly sorry, and I ask you to forgive me"],
        Console => &["there now", "all will be well", "all will be well, you will see", "I am sorry you are troubled, and all will be well"],
        Insist => &["I insist", "I must insist", "I do insist, and I will not be moved", "I insist, and I say it again: I will not be moved"],
        Threaten => &["careful", "you had better take care", "you had better take care, or you will be sorry",
            "I warn you, you will be sorry if you do not take care"],
        Invite => &["come", "come with me", "will you come along with me?", "I would be glad if you would join me"],
        AskToJoin => &["can I come?", "may I join you?", "would you mind if I joined you?", "I wonder whether I might join you"],
        Dismiss => &["go", "go away", "be off with you", "I have nothing more to say to you; be off"],
    }
}

/// The thing as a noun phrase: counted ("three loaves"), with an article for one, or definite.
pub(super) fn noun_phrase(t: &Thing, how: u8) -> String {
    let mass = trade_mass(t.name);
    let n = t.count as u32;
    let (unit, many) = if mass { ("portion".to_string(), format!("{} of {}", plural("portion"), t.name)) } else { (t.name.to_string(), plural(t.name)) };
    let one = if mass { format!("{unit} of {}", t.name) } else { unit };
    match (how, n) {
        (_, 0) => format!("no {}", if mass { t.name.to_string() } else { many }),
        (2, 1) if mass => format!("the {}", t.name),
        (2, 1) => format!("the {one}"),
        (2, _) => format!("the {}", if mass { t.name.to_string() } else { many }),
        (1, 1) => format!("{} {one}", lingua::english::noungroup::article_a(&one)),
        (_, _) => format!("{} {}", num(n), if n == 1 { one } else { many }),
    }
}

/// One line of trade talk: a thing, how many, perhaps what it costs, said by
/// someone with these Wits and this tension. Acts of trade only; any other act
/// is spoken as an offer.
pub fn say_trade(act: Act, tone: Tone, thing: &Thing, speaker: &Speaker, seed: u64) -> String {
    let lv = level(speaker);
    let pick = |salt: u64, n: u32| draw_below(seed, stream::VOICE, speaker.id.0 as u64, (act as u64) << 8 | tone as u64, salt, n) as usize;
    let (n1, na, nd) = (noun_phrase(thing, 0), noun_phrase(thing, 1), noun_phrase(thing, 2));
    let pr = thing.price.map_or(String::new(), |p| format!("for {}", coins(p)));
    let it = if thing.count == 1 || trade_mass(thing.name) { "it" } else { "them" };
    let be = if thing.count == 1 { "is" } else { "are" };
    let sell = if thing.price.is_some() { "sell" } else { "offer" };
    let (k, l) = (pick(1, 3), lv.0);
    let (np, due) = (join(&[&n1, &pr]), thing.price.map_or(String::new(), |p| format!("that will be {}", coins(p))));
    let pay = thing.price.map_or(format!("you will have {n1}"), |p| format!("I will pay {} for {n1}", coins(p)));
    // (sentences, opened, closed)
    let o = |s: String| (vec![s], false, false);
    let op = |s: String| (vec![s], true, false);
    let cl = |s: String| (vec![s], false, true);
    let jd = |due: &str, line: String| if due.is_empty() { vec![line] } else { vec![line, due.to_string()] };
    let (ss, opened, closed) = match (act, l) {
        (Act::Request, 0) => o(format!("I want {np}")),
        (Act::Request, 1) => o([format!("I would like {np}"), format!("can I buy {np}?"), format!("could you sell me {np}?")][k].clone()),
        (Act::Request, _) => [op(format!("if you are willing to sell, I would like to buy {np}")), cl(format!("I would like to buy {np}, if you can spare {it}"))][k % 2].clone(),
        (Act::Accept, 0) => op(format!("yes, {np}")),
        (Act::Accept, 1) => [op(format!("very well, {np} it is")), o(format!("I accept {np}")), op(format!("agreed, {np}"))][k].clone(),
        (Act::Accept, _) if k == 0 && thing.price.is_some() => cl(format!("I accept {np}, if that is your price")),
        (Act::Accept, _) => [cl(format!("I accept {np}, and gladly")), cl(format!("I accept {np}, and I am glad of it"))][k % 2].clone(),
        (Act::Refuse, 0) => op(format!("no, not {np}")),
        (Act::Refuse, 1) => o([format!("I cannot agree to {np}"), format!("I will not agree to {np}"), format!("{np} will not do")][k].clone()),
        (Act::Refuse, _) => [cl(format!("I cannot agree to {np}, although I wish I could")), op(format!("although I would like to oblige you, I cannot agree to {np}"))][k % 2].clone(),
        (Act::Give, 0) => (jd(&due, format!("here, {na}")), true, false),
        (Act::Give, 1) => (jd(&due, [format!("here {be} {na}"), format!("take {n1}"), format!("I give you {na}")][k].clone()), false, false),
        (Act::Give, _) => (jd(&due, [format!("here {be} {na}, and I hope {it} serves you well"), format!("please take {na}, and use {it} well")][k % 2].clone()), false, true),
        (Act::Thank, 0) => o(format!("thanks for {nd}")),
        (Act::Thank, 1) => o([format!("thank you for {nd}"), format!("many thanks for {nd}"), format!("I thank you for {nd}")][k].clone()),
        (Act::Thank, _) => cl([format!("thank you very much for {nd}, and I am truly grateful"), format!("I am truly grateful to you for {nd}")][k % 2].clone()),
        (Act::Promise, 0) => o(pay),
        (Act::Promise, 1) => [o(format!("I promise that {pay}")), cl(format!("{pay}, I promise")), op(format!("you have my word: {pay}"))][k].clone(),
        (Act::Promise, _) => [cl(format!("I promise that {pay}, and I will keep my word")), op(format!("you have my word that {pay}"))][k % 2].clone(),
        (_, 0) => o(format!("{np}?")),
        (_, 1) => o([format!("I can {sell} you {np}"), format!("you can have {np}"), format!("{np}, if you want {it}")][k].clone()),
        (_, _) => [op(format!("if you are interested, I can {sell} you {np}")), cl(format!("I can {sell} you {np}, if you would like {it}"))][k % 2].clone(),
    };
    dress(ss, (opened, closed), tone, lv)
}

/// A piece of work as one person puts it to another.
pub struct Work<'a> {
    /// What is wanted brought or made, with its count (the price field is not read).
    pub wants: Option<Thing<'a>>,
    /// Where it is fetched from or done ("the mill").
    pub place: Option<&'a str>,
    /// What it pays, when the speaker holds the terms.
    pub pay: Option<u32>,
    /// The one who set it, when the speaker only heard of it. A speaker who heard of it names that person
    /// and the place and gives no terms, whatever `pay` holds.
    pub heard_of: Option<&'a str>,
}

/// One line about a piece of work: the one who set it puts it with its pay (in two sentences, or one), and a third
/// party names who needs someone and sends the asker to them for the pay. The seed varies the wording.
pub fn say_work(work: &Work, tone: Tone, speaker: &Speaker, seed: u64) -> String {
    let lv = level(speaker);
    let k = if lv.0 == 0 { 0 } else { draw_below(seed, stream::VOICE, speaker.id.0 as u64, 0x574f_524b ^ tone as u64, 1, 3) as usize };
    let what = work.wants.as_ref().map(|t| noun_phrase(t, 0));
    let (ss, opened, closed) = match work.heard_of {
        Some(who) => {
            let post = work.place.map_or(String::new(), |p| format!(" at {p}"));
            let need = what.map_or(format!("{who} needs someone{post}"), |w| format!("{who} needs {w}{post}"));
            let ask = [format!("you will have to ask {who} about the pay"), format!("ask {who} about the pay"), format!("{who} can tell you what it pays")][k].clone();
            if lv.0 == 0 { (vec![need, ask], false, false) } else { (vec![format!("I heard {need}"), ask], false, false) }
        }
        None => {
            let task = match (&what, work.place) {
                (Some(w), Some(p)) => format!("{w} from {p}"),
                (Some(w), None) => w.clone(),
                (None, Some(p)) => format!("a hand at {p}"),
                (None, None) => "a hand".to_string(),
            };
            match (work.pay.map(|c| format!("I will pay you {}", coins(c))), k) {
                (Some(p), 0) => (vec![task, p], false, false),
                (Some(p), 2) if what.is_some() => (vec![format!("{p} if you bring me {task}")], false, true),
                (Some(p), _) => (vec![format!("I need {task}"), p], false, false),
                (None, 0) => (vec![format!("I need {task}")], false, false),
                (None, _) => (vec![format!("I could use {task}")], false, false),
            }
        }
    };
    dress(ss, (opened, closed), tone, lv)
}

/// A keeper who wants more than was offered answers in one line: the sum, and the deal that follows at it.
pub fn say_counter(price: u32, thing: Option<&Thing>, tone: Tone, speaker: &Speaker, seed: u64) -> String {
    let lv = level(speaker);
    let k = if lv.0 == 0 { 0 } else { draw_below(seed, stream::VOICE, speaker.id.0 as u64, 0x434e_5452 ^ tone as u64, 1, 3) as usize };
    let sum = coins(price);
    let line = match (k, thing) {
        (1, Some(t)) => format!("{} for {sum}, and we have a deal", noun_phrase(t, 2)),
        (2, _) => format!("make it {sum} and we have a deal"),
        _ => format!("{sum}, and we have a deal"),
    };
    dress(vec![line], (false, true), tone, lv)
}
