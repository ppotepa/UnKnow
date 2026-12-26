//! The meaning of a dialogue line.

use super::*;

/// The form of a parse, and with the message switch on ([`super::set_message`]) the message its recipe gives beside it
/// (contract C6): none when the construction has no recipe or the tree is not its shape. The form is the same either way.
pub(super) fn meaning(spec: &str, p: &Parse, words: &[Word]) -> Option<(Form, Option<crate::mcl::Message>)> {
    let form = form(spec, p, words)?;
    let message = if super::message_on() { super::recipes::message(p.construction, &p.tree, words) } else { None };
    Some((form, message))
}

fn form(spec: &str, p: &Parse, words: &[Word]) -> Option<Form> {
    let t = &p.tree;
    let has = |role| t.find(role).is_some();
    let word = |role: &str| {
        let n = &t.nodes[t.find(role)?];
        (n.to == n.from + 1).then(|| words[n.from].text.as_str())
    };
    let noun = |role| {
        let (c, _) = lexicon::lookup(word(role)?).noun?;
        Some((c, legend::get(c.mcl())?.class))
    };
    let number = |role| {
        let raw = word(role)?;
        lexicon::number_word(raw).or_else(|| raw.parse().ok()).filter(|n| *n > 0)
    };
    let count = || number("count");
    let label = |role: &str| {
        let n = &t.nodes[t.find(role)?];
        let span = words.get(n.from..n.to)?;
        let label = span.iter().map(|w| w.orig.as_str()).collect::<Vec<_>>().join(" ");
        crate::mcl::good_name(&label).then_some(label)
    };
    Some(match spec {
        "day-account" => Form::DayAccount { yesterday: word("day")? == "yesterday" },
        "met-person" => Form::Acquaintance {
            name: label("patient")?,
            when: if has("today") { super::super::Time::Today } else if has("yesterday") { super::super::Time::Yesterday } else { super::super::Time::Earlier },
        },
        "named-hours" | "named-opens" | "named-owner" => Form::NamedWork {
            label: label("label")?,
            query: match spec {
                "named-owner" => Work::Owner(Concept::Place),
                _ => Work::Hours { place: Some(Concept::Place),
                    when: if spec == "named-opens" { Hours::Opening } else if has("night") { Hours::Night } else { Hours::Now } },
            },
        },
        "manager-here" | "manager-you" => Form::Work(Work::ManagerHere { addressed: spec == "manager-you" }),
        "supervisor" => Form::Work(Work::Supervisor),
        "detail" => Form::Detail(match word("detail")? {
            "age" => Detail::Age,
            "name" => Detail::Name,
            "occupation" => Detail::Occupation,
            "profession" => Detail::Profession,
            _ => return None,
        }),
        "ask-name" => Form::Alias(Alias::Detail(Detail::Name)),
        "ask-occupation" => Form::Alias(Alias::Detail(Detail::Profession)),
        "ask-previous-answer" => Form::Alias(Alias::PreviousAnswer),
        "give-thanks" => Form::Alias(Alias::Thanks),
        "ask-tired" => Form::Alias(Alias::Tired),
        "ask-who-needs-help" => Form::Alias(Alias::Help),
        "ask-clock" => Form::Alias(Alias::Clock),
        "ask-calendar" => Form::Alias(Alias::Calendar),
        "yes" | "no" => Form::Confirmation(spec == "yes"),
        "nominal" => {
            let (item, Class::Place | Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            Form::Nominal(item)
        }
        "greet" => Form::Courtesy(Act::Greet),
        "farewell" => Form::Courtesy(Act::Farewell),
        "thank" => Form::Courtesy(Act::Thank),
        "past-ask" | "past-give" | "past-pay" | "past-meeting" | "past-loan" => {
            let event = match spec {
                "past-ask" => Concept::Ask,
                "past-give" => Concept::Give,
                "past-pay" => Concept::Pay,
                "past-loan" => Concept::Lend,
                _ => Concept::Meet,
            };
            let item = if has("item") { Some(noun("item")?.0) } else { None };
            Form::Memory { event, item }
        }
        "said" => Form::ReportAnswer,
        "repeat" => Form::Repeat,
        "knowledge" => Form::Knowledge(noun("item")?.0),
        "condition" => {
            let query = if has("comparison") { Condition::Better }
                else if !has("state") { Condition::General }
                else if word("state")? == "well" { Condition::Well }
                else { Condition::Feeling };
            Form::Condition { query, today: has("time") }
        }
        "meal" => Form::Meal(if has("site") {
            let (place, Class::Place) = noun("place")? else { return None };
            if !matches!(place, Concept::Inn | Concept::Shop) { return None; }
            Some(place)
        } else { None }),
        "sleep-tonight" => Form::SleepTonight,
        "wares" => Form::Wares,
        "counter" => Form::Counter(count()?),
        "quote-total" => Form::QuoteAsk(crate::asked::QuoteAsk::Total),
        "quote-unit" => Form::QuoteAsk(crate::asked::QuoteAsk::Unit),
        "quote-quantity" => Form::QuoteAsk(crate::asked::QuoteAsk::Quantity),
        "check-price" => Form::CheckPrice(count()?),
        "give-coins" => Form::GiveCoins(count()?),
        "lot-bid" => Form::LotBid { qty: count()?, coins: number("sum")? },
        "bring-lot" => Form::BringLot,
        "can-pay-later" => Form::CanPayLater(number("sum")?),
        "refuse-item" => {
            let (item, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            Form::Decline { item, today: has("time") }
        }
        "take-single" => Form::TakeSingle,
        "take-count" if has("purchase") => Form::TakeCount(count()?),
        "take-count" => Form::QuantityOnly(count()?),
        "take-selected" => Form::TakeSelected,
        "price" if has("selection") => Form::PriceSelected,
        "take-named" => {
            let (item, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            let count = if has("pair") { Some(2) } else if has("count") { Some(count()?) } else { None };
            Form::TakeNamed { item, count }
        }
        "high-price" => Form::HighPrice,
        "trade" => Form::Trade { barter: word("action")? == "barter" },
        "challenge" => Form::Challenge {
            why: has("reason"),
            past: has("past") || has("earlier") || has("done"),
            aspect: if has("habit") { Some(Aspect::Habit) }
                else if has("ongoing") || has("earlier") { Some(Aspect::Ongoing) }
                else if has("done") { Some(Aspect::Done) } else { None },
        },
        "why" => Form::Why,
        "closeness" => Form::Closeness { name: label("name")? },
        "waiting" => Form::Waiting { name: if has("name") { Some(label("name")?) } else { None } },
        "withdraw-said" => Form::Withdraw,
        "held-how" => Form::Held(Held::HowKnow),
        "held-true" => Form::Held(Held::True),
        "held-who" => Form::Held(Held::WhoSays),
        "held-same" => Form::Held(Held::SameSay { name: label("name")? }),
        "held-else" => Form::Held(Held::WhoElse),
        "held-saw" => Form::Held(Held::Saw),
        "held-where" => Form::Held(Held::Heard),
        "dispute-matter" => {
            // the verb must be one whose view is of the family Conflict (fight, attack, quarrel, argue)
            let table = super::super::families::families();
            let verb = word("v")?;
            let view = super::super::morph::analyse(verb).into_iter().find_map(|r| {
                (r.cat == super::super::morph::Cat::Verb).then(|| table.view_of(r.lemma)).flatten().filter(|v| table.family_name(*v) == "Conflict")
            })?;
            let who = word("who").unwrap_or("");
            Form::DisputeMatter {
                event: crate::concepts::from_mcl(table.concept(view))?,
                listener: who == "you",
                name: if has("name") { Some(label("name")?) } else { None },
            }
        }
        "why-left" => Form::WhyLeft,
        "way" => {
            let (goods, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            Form::Way { mine: word("who")? == "i", goods, possible: word("modal")? == "could" }
        }
        "task-outcome" => {
            let (good, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            Form::TaskOutcome { good }
        }
        "story-another" => Form::Story(Story::Another),
        "story-next" => Form::Story(Story::Next),
        "story-first" => Form::Story(Story::First),
        "story-last" => Form::Story(Story::Last),
        "story-who" => Form::Story(Story::Who),
        "story-why" => Form::Story(Story::Why),
        "story-when" => Form::Story(Story::When),
        "story-where" => Form::Story(Story::Where),
        "story-again" => Form::Story(Story::Again),
        "story-stop" => Form::Story(Story::Stop),
        // "Tell me about the inn." asks what the place is (`about-the-place`)
        "story-about" => Form::Story(Story::About(noun("item").map(|n| n.0).filter(|c| !super::super::reference::is_place_concept(*c))?)),
        "where" => Form::Where,
        "referral" => {
            let (c, Class::Trade) = noun("trade")? else { return None };
            Form::WhyTrade(c)
        }
        "topic" => {
            match noun("topic")? {
                (c, Class::Thing | Class::Material | Class::Animal) => Form::Topic(c),
                (c, Class::Place) => Form::Route { query: Route::Continue, destination: Some(c) },
                (c, Class::Trade) => Form::TradeRole(c),
                // an office is a person one looks for at a place of their own: not a child or a stranger
                (c, Class::Person) if !crate::mcl::dict::related(c.mcl(), crate::mcl::dict::Rel::FoundAt).is_empty() => Form::TradeRole(c),
                _ => return None,
            }
        }
        "location" | "bearing" | "near" | "near-home" | "distance" | "duration" => {
            let query = match spec {
                "location" => Route::Location,
                "bearing" => Route::Bearing,
                "near" => Route::Near,
                "near-home" => Route::FromHome,
                "distance" => Route::Distance,
                _ => Route::Duration,
            };
            let destination = if has("place") {
                let (c, Class::Place) = noun("place")? else { return None };
                Some(c)
            } else { None };
            Form::Route { query, destination }
        }
        "spouse" => Form::Kin(Kin::Spouse),
        "partner" => Form::Kin(Kin::Partner),
        "children" => Form::Kin(Kin::Children),
        "family-near" => Form::Kin(Kin::FamilyNear),
        "residence" => Form::Kin(Kin::Residence),
        "housemates" => Form::Kin(Kin::Housemates),
        "crop" => Form::Work(Work::Crop),
        "coworkers" => Form::Work(Work::Others),
        "open-up" => Form::Work(Work::Open(None)),
        "hours-there" => Form::SiteHours(if has("night") { Hours::Night } else { Hours::Now }),
        "opens-when" if has("pronoun") => Form::SiteHours(Hours::Opening),
        "owner" if has("pronoun") => Form::SiteOwner,
        "hours" | "opens-when" | "start-of-work" | "manager" | "own-place" | "owner" | "work-at" => {
            let place = if has("place") {
                let (c, Class::Place) = noun("place")? else { return None };
                Some(c)
            } else { None };
            Form::Work(match spec {
                "manager" => Work::Manager(place?),
                "owner" => Work::Owner(place?),
                "own-place" => Work::Own(place.unwrap_or(Concept::Place)),
                "work-at" => Work::At(place?),
                "opens-when" | "start-of-work" => Work::Hours { place, when: Hours::Opening },
                _ => Work::Hours { place, when: if has("night") { Hours::Night } else { Hours::Now } },
            })
        }
        "all" => Form::All,
        "rephrase" => Form::Rephrase,
        "withdraw" => Form::Payment(Payment::Withdraw),
        "credit" => Form::Payment(if word("time")? == "later" { Payment::Later } else { Payment::Credit }),
        "cannot-pay" => Form::Payment(Payment::CannotPay),
        "repay" => Form::Payment(Payment::Repay),
        "news" => Form::Notice(Notice::News),
        "more-news" => Form::Notice(Notice::More),
        "today" => Form::Notice(Notice::Today),
        "other-needs" => Form::Notice(Notice::OtherHelp),
        "jobs" => Form::Notice(Notice::Jobs),
        "need-work" => Form::Notice(Notice::NeedWork),
        "hiring" => Form::Notice(Notice::Hiring),
        "hiring-here" => Form::Notice(Notice::HiringHere),
        "continue" => Form::Continue,
        "roles-listener" | "roles-speaker" => Form::Roles { agent_is_listener: spec == "roles-listener" },
        "daypart" => Form::Daypart(noun("part")?.0),
        "origin" => Form::Origin,
        "home" => Form::Residence(Residence::Where),
        "live-at" => Form::Residence(match word("place")? {
            "here" => Residence::Here,
            "there" => Residence::There,
            _ => return None,
        }),
        "newcomer" => Form::Personal(Personal::Newcomer),
        "glad" => Form::Personal(Personal::Glad),
        "help" => Form::Personal(Personal::Help),
        "need" => Form::Personal(Personal::Need(None)),
        "need-item" => {
            let (item, Class::Thing | Class::Material) = noun("item")? else { return None };
            if item == Concept::Help { Form::Personal(Personal::Help) }
            else { Form::Personal(Personal::Need(Some(item))) }
        }
        "purpose" => Form::Personal(Personal::Purpose),
        "ask-local-seller" => {
            let goods = &t.nodes[t.find("goods")?];
            let ware = words.get(goods.from..goods.to)?.iter().map(|w| w.text.clone()).collect();
            let completion = graph::fill_line("Who sells {goods}?", t, words)?;
            Form::LocalSeller { ware, completion }
        }
        _ => {
            let action = match spec {
                "price" => Goods::Price,
                "check-quantity" => Goods::CheckQuantity,
                "stock" => Goods::Stock,
                "available" => Goods::Available,
                "request" => Goods::Request,
                "want" => Goods::Want,
                "for-sale" => Goods::ForSale,
                "take-plural" => Goods::Take { pair: words[t.nodes[t.find("scope")?].from].text == "both" },
                "borrow" => Goods::Borrow { yours: has("owner") },
                "short-loan" => Goods::ShortLoan,
                "revise-sum" => Goods::ReviseSum,
                "bid" => Goods::Bid,
                "bid-owned" => Goods::BidOwned,
                "offer-sale" => Goods::OfferSale,
                "bid-amount" => Goods::BidAmount,
                _ => return None,
            };
            let item = if has("item") {
                let (c, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
                Some(c)
            } else { None };
            let count = if has("count") { Some(count()?) } else { None };
            Form::Goods { action, item, count }
        }
    })
}
