//! The methods of a response.

use super::*;

impl Response {
    /// The bare part that answers the question asked, where this answer has one.
    pub fn short_words(&self) -> Option<String> {
        match self {
            Self::Route { query, dx, dy, range, .. } => directions_short(*query, *dx, *dy, *range),
            _ => None,
        }
    }

    pub fn words(self) -> String {
        match self {
            Self::CheckWord(d) => return format!("Did you mean my {}?", d.word()),
            Self::Well { query, same } => {
                use super::super::dialogue::Condition;
                match query {
                    Condition::Well => "Yes, I'm fine.",
                    Condition::Feeling if same => "Still feeling fine, thanks.",
                    Condition::Better if same => "About the same. I feel well.",
                    _ => "I feel fine, thanks.",
                }
            }
            Self::StockReason(c) => return format!("I haven't any {} to spare.", noun(c)),
            Self::NoWares { explain: false } => "I have nothing to sell right now.",
            Self::NoWares { explain: true } => "I haven't anything to spare.",
            Self::NoNeeds => "I don't need anything right now.",
            Self::NotBuying => "No, I'm not looking to buy anything right now.",
            Self::AskGoods => "What are you offering?",
            Self::GoodsAt { site, mine: true, .. } => return format!("What I sell is at {site}, not here."),
            Self::GoodsAt { site, mine: false, .. } => return format!("I don't sell anything at {site}."),
            Self::WhichReason => "What are you asking about?",
            Self::Wares { items, invitation } => {
                let mut goods: Vec<_> = items.into_iter().map(noun).collect();
                let last = goods.pop().unwrap_or("nothing");
                let list = if goods.is_empty() { last.into() } else { format!("{} and {last}", goods.join(", ")) };
                return if invitation { format!("I can sell you {list}.") } else { format!("I sell {list}.") };
            }
            Self::Bid { item, qty, coins } => {
                let goods = match qty {
                    None => noun(item).to_owned(),
                    Some(n) => format!("{n} {} of {}", if n == 1 { "measure" } else { "measures" }, noun(item)),
                };
                return format!("I'd pay {coins} {} for {goods}.", if coins == 1 { "coin" } else { "coins" });
            }
            Self::DeclineDelivery(item) => return format!("No need to bring me any {}.", noun(item)),
            Self::AwaitDelivery => "Come back when you have the goods.",
            Self::NoBid { item, question, lot } => {
                let good = crate::english::lexicon::noun_word(item, !crate::english::lexicon::entry(item).mass);
                return match question {
                    super::super::Act::Offer => format!("Thanks, but I'm not looking to buy {good}."),
                    super::super::Act::AskWh(_) => format!("I can't offer you anything for your {good}."),
                    _ if lot => format!("No, I'll pass on the {good} at that price."),
                    _ => format!("No, I'm not buying {good} right now."),
                };
            }
            Self::NoPrice(item) => return format!("I can't quote a price. I have no {}.", noun(item)),
            Self::SoldOut(item) => return format!("I've no {} for sale.", noun(item)),
            Self::QuoteDetail { scope, qty, coins } => {
                use crate::asked::QuoteAsk;
                let unit = if coins == 1 { "coin" } else { "coins" };
                return match scope {
                    QuoteAsk::Total => format!("That's {coins} {unit} for {qty}."),
                    QuoteAsk::Unit if qty == 1 => format!("That's {coins} {unit} for one."),
                    QuoteAsk::Unit => format!("That's {coins} {unit} each for these {qty}."),
                    QuoteAsk::Quantity => format!("That's for {qty}, at {coins} {unit} in all."),
                };
            }
            Self::LastPrice { coins, counter } => {
                let unit = if coins == 1 { "coin" } else { "coins" };
                return if counter { format!("No, I need {coins} {unit}.") } else { format!("{coins} {unit} is the lowest I can go.") };
            }
            Self::WhichPeople => "Who do you mean?",
            Self::AbsentKin(super::super::Concept::Child) => "Which children do you mean? I don't have any.",
            Self::AbsentKin(super::super::Concept::Spouse) => "Who do you mean? I'm not married.",
            Self::AbsentKin(_) => "Whose family do you mean? I don't have one.",
            Self::FamilyNear(Range::Here | Range::Near) => "Yes, I have family living close by.",
            Self::FamilyNear(Range::Walk) => "My nearest relative lives a short walk from here.",
            Self::FamilyNear(Range::Far) => "No, even my nearest relative lives quite far from here.",
            Self::Relatives { subject, homes } => {
                let group = match subject {
                    super::super::Concept::Spouse => "My spouse lives",
                    super::super::Concept::Child => "My children live",
                    _ => "My family lives",
                };
                let names: Vec<_> = homes.iter().map(|(name, _)| name.as_str()).collect();
                return format!("{group} at {}.", names.join(" and "));
            }
            Self::Spouse(name) => return format!("I'm married to {name}."),
            Self::Crop { farmer: true } => "I grow grain.",
            Self::Crop { farmer: false } => "I'm not a farmer.",
            Self::Workplace { site, matches } => return format!("{}, I work at {site}.", if matches { "Yes" } else { "No" }),
            Self::WorkHere { site, other: Some(other), .. } =>
                return format!("I work at {site}. I don't know who owns the {}.", noun(other)),
            Self::WorkHere { site, here: true, .. } => return format!("I work here at {site}. I can't say who owns it."),
            Self::WorkHere { site, here: false, .. } => return format!("I work at {site}. I don't know who owns this place."),
            Self::UnknownOwner(site) => return format!("I don't know who owns the {}.", noun(site)),
            Self::CannotOpen(site) => return format!("I can't open the {} for you.", noun(site)),
            Self::Residence { home, name, asked } => {
                let answer = match asked { None => "", Some(p) if p == home => "Yes, ", Some(_) => "No, " };
                return format!("{answer}I live at {name}.");
            }
            Self::Schedule { site, opens, closes, when, open, request, .. } => {
                use super::super::dialogue::Hours;
                return match (when, open, request) {
                    (Hours::Opening, _, _) => format!("{site} opens at {opens}:00."),
                    (Hours::Closing, _, _) => format!("{site} closes at {closes}:00."),
                    (Hours::Night, true, _) => format!("Yes, {site} is open at night until {closes}:00."),
                    (Hours::Night, false, _) => format!("No, {site} is shut at night. We close at {closes}:00."),
                    (_, true, true) => format!("{site} is already open."),
                    (_, false, true) => format!("I can't open up now. {site} opens at {opens}:00."),
                    (_, true, _) => format!("Yes, {site} is open."),
                    (_, false, _) => format!("No, {site} is closed."),
                };
            }
            Self::KeepShop(site) => return format!("I'm the shopkeeper at {site}."),
            Self::UnknownManager { supervisor: true } => "I can't say who my boss is.",
            Self::UnknownManager { supervisor: false } => "I don't know who runs this place.",
            Self::OtherWorker(Some(name)) => return format!("{name} is working here too."),
            Self::OtherWorker(None) => "I don't see anyone else working here.",
            Self::UnknownHours(site) => return format!("I don't know when the {} is open.", noun(site)),
            Self::AwayFromWork => "I'm away from work. I can't open up from here.",
            Self::WhichPlace => "Which place do you mean?",
            Self::UnknownPlace(place) => return format!("I don't know the way to the {}.", noun(place)),
            Self::Housemates(names) => match names.split_last() {
                None => "I live alone.",
                Some((last, [])) => return format!("I live with {last}."),
                Some((last, rest)) => return format!("I live with {} and {last}.", rest.join(", ")),
            },
            Self::Fellows(names) => match names.split_last() {
                None => "I work alone.",
                Some((last, [])) => return format!("I work with {last}."),
                Some((last, rest)) => return format!("I work with {} and {last}.", rest.join(", ")),
            },
            Self::Regulars(names) => match names.split_last() {
                None => "Hardly anyone comes here.",
                Some((last, [])) => return format!("{last} comes here."),
                Some((last, rest)) => return format!("{} and {last} come here.", rest.join(", ")),
            },
            Self::YourChoice => "That's up to you.",
            Self::Consider => "I'll think about it.",
            Self::Route { query, destination, name, dx, dy, range, .. } =>
                return directions(query, destination, &name, dx, dy, range),
            Self::WhichItem => "Which one do you mean?",
            Self::WhichJob => "Which job do you mean?",
            Self::CashOnly => "You'll need to pay up front.",
            Self::ComeBack => "Come back when you can pay.",
            Self::NoLoan => "Even so, I won't lend you the coins.",
            Self::Agreed => "All right.",
            Self::GoodLuck => "Good luck.",
            Self::Welcome => "Welcome to town.",
            Self::Appreciate => "Thank you.",
            Self::NoMoreNews => "I haven't heard any more news.",
            Self::NothingOwed { mine: true } => "I don't owe you anything.",
            Self::NothingOwed { mine: false } => "You don't owe me anything.",
            Self::Trusts { name, yes: true } => return format!("I trust {name}."),
            Self::Trusts { name, yes: false } => return format!("I don't trust {name}."),
            Self::TrustsYou { yes: true } => "I trust you.",
            Self::TrustsYou { yes: false } => "I don't trust you.",
            Self::GoAway => "Go away.",
            Self::AwaitsAnswer => "I'm waiting for your answer.",
            Self::AwaitsPromise => "I'm waiting for what you promised.",
            Self::AwaitsNobody => "I'm not waiting for anyone.",
            Self::StaysYet => "I don't have to go yet.",
            Self::WasThere => "I was there.",
            Self::KnownToAll => "Everyone knows that.",
            Self::KnowsThem => "I know them.",
            Self::Matter(c) => return format!("It was about the {}.", noun(c)),
            Self::MatterOf(name) => return format!("It was about {name}."),
            Self::WhenItComes => "We'll talk about it when it comes to that.",
            Self::NothingMade => "I haven't made anything today.",
            Self::NothingHeld => "I'm not carrying anything.",
            Self::NoReason => "I can't say why.",
            Self::NothingMore => "That's all I remember.",
            Self::NoNewsToday => "I haven't heard any news today.",
            Self::NoOtherHelp => "I haven't heard of any new trouble.",
            Self::NoJobs => "I don't know of any jobs right now.",
            Self::NoHiring => "I haven't heard of anyone hiring.",
            Self::NoJobHere => "I don't have a job for you right now.",
            Self::PriceCheck { coins, acceptable } => {
                let unit = if coins == 1 { "coin" } else { "coins" };
                return if acceptable { format!("Yes, I'll take {coins} {unit}.") }
                    else { format!("No, I'd need {coins} {unit}.") };
            }
            Self::NoHelpNeeded => "No, thank you. I'm managing.",
            Self::ToolUse(tool) => return format!("I use the {} for work.", noun(tool)),
            Self::Unfamiliar => "I don't trust you enough to lend it to you.",
            Self::NotCarrying => "I don't have it with me.",
            Self::NoCoinLoans => "I don't lend money.",
            Self::QuoteSize { requested, actual } => return format!("{}, that's for {}.",
                if requested == actual { "Yes" } else { "No" }, super::super::lexicon::say_number(actual)),
            Self::Suggestion(t) => return format!("I thought the {} might know.", noun(t)),
            Self::WhichTrade(t) => return format!("What do you mean about the {}?", noun(t)),
            Self::WhichClaim => "Which part of what I said do you mean?",
            Self::Deny { why: false, .. } => "No. I meant what I said.",
            Self::Deny { why: true, .. } => "I wasn't trying to mislead you.",
            Self::Decline => "I'd rather not discuss that.",
            Self::AllClaims => "All of it? Tell me what you think I got wrong.",
            Self::AllWords => "Then could you say the whole thing another way?",
            Self::WhichSet => "All of what?",
            Self::WhichQuestion => "Do you mean what you asked me before?",
            Self::Continue => "Go on. I'm listening.",
            Self::NoBarter => "I only take coins.",
            Self::NoStock => "I have nothing to barter.",
            Self::NoRecord => "I don't remember that.",
            Self::Later => "Another time, perhaps.",
            Self::Learnt => "I did not know that. I will remember it.",
            Self::Means(line) => {
                // "I" and a name keep their capital; the line's own end mark gives way to the question's
                let first = line.split(|c: char| !c.is_alphabetic() && c != '\'').next().unwrap_or("");
                let keep = first == "I" || first.starts_with("I'") || crate::english::graph::classes::classify(&first.to_lowercase()).first().is_none_or(|w| w.cls.is_empty());
                let mut chars = line.chars();
                let low = chars.next().map_or(String::new(), |f| f.to_lowercase().collect::<String>() + chars.as_str());
                let rest = if keep { line.as_str() } else { low.as_str() };
                return format!("Do you mean, {}?", rest.trim_end_matches(['.', '!', '?']));
            }
            Self::NoFollow => "Then I don't follow.",
            Self::AndYou => "And you?",
            Self::Neither => "Neither.",
            Self::Caught { asked, them } => return [asked.as_str(), "? What about ", if them { "them" } else { "it" }, "?"].concat(),
            Self::AboutWork => "What do you want to know about my work?",
            Self::Doubtful => "I doubt it.",
            Self::NobodySays => "Nobody says much about you.",
            Self::Believed => "I believe you.",
        }.into()
    }
}
