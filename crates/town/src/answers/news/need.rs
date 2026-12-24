//! Its own unmet need of a good is the work a resident has to give: the need said, and what it would pay for the good.
use super::*;
use crate::answers::selfmodel::wants::needed;

/// "I need timber.": for a visitor only, so that the talk of two residents does not depend on the books. `None` with no
/// need.
pub(crate) fn own_need(a: &Ask) -> Option<SpeechPlan> {
    if a.asker.index() < a.g.sim.bodies().len() {
        return None;
    }
    let item = needed(a.me, a.g, a.now)?;
    Some(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(item)).certainty(Certainty::Sure).register(a.reg).said())
}

/// What it would pay for what it needs, a sentence of its own ("I can pay 5 coins for timber."); none when its purse is
/// empty.
pub(crate) fn need_price(a: &Ask) -> Option<SpeechPlan> {
    let item = needed(a.me, a.g, a.now)?;
    let funds = a.g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(a.me)));
    let coins = funds.min(crate::reply::CEILING);
    (coins > 0).then(|| Say::new(Act::Offer, Concept::Pay).agent(Np::Speaker).thing(Np::Bare(item)).coins(coins).register(a.reg).said())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::mcl::{legend, Message};
    use lingua::speech_plan::LanguageContext;

    fn say(p: &SpeechPlan) -> String {
        let mut every = Concept::every();
        every.sort();
        every.dedup();
        let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
        crate::test_tongue::tongue().realize(p, &cx).text
    }

    /// With every room bare, a workplace is short of what its work takes: that is the job a visitor is told of.
    #[test]
    fn a_need_is_the_work_given_and_has_an_amount() {
        crate::answer::old_composer();
        let f = crate::graph_view::fixture::fx();
        let mut living = crate::living::Living::seed(f.sim.world(), 1);
        living.things = world::things::Things::new();
        let g = Ground { living: Some(&living), ..f.ground() };
        let me = f.sim.world().people.iter().map(|p| p.id).find(|&p| needed(p, &g, f.sim.now()).is_some()).expect("one is short");
        let item = needed(me, &g, f.sim.now()).expect("short");
        let a = Ask { me, asker: f.player(), now: f.sim.now(), reg: lingua::marks::Register::Plain, g: &g, mentioned: &[] };
        let work = say(&request_work(&a).expect("the need is work"));
        assert!(work.contains("need"), "{work}");
        let name = legend::name_of(item.mcl());
        let asked = Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Need agent:n1 theme:n2 amount:n3 t:now | n1 En addressee | n2 En D {name} | n3 En asked"))
            .expect("a message");
        let own = crate::answers::own::Ask { me, asker: f.player(), now: f.sim.now(), reg: lingua::marks::Register::Plain, g: &g, intent: true };
        let amount = say(&crate::answers::selfmodel::wants::answer(&own, &asked).expect("an amount"));
        assert!(amount.contains("need") && !amount.contains("Ask"), "{amount}");
    }

    /// What it would pay follows as a sentence of its own, and needs a purse.
    #[test]
    fn the_price_of_a_need_is_said_as_a_bid() {
        crate::answer::old_composer();
        let f = crate::graph_view::fixture::fx();
        let mut living = crate::living::Living::seed(f.sim.world(), 1);
        living.things = world::things::Things::new();
        let short = Ground { living: Some(&living), ..f.ground() };
        let me = f.sim.world().people.iter().map(|p| p.id).find(|&p| needed(p, &short, f.sim.now()).is_some()).expect("one is short");
        living.ledger.open(crate::ledger::Account::Person(me), 20);
        let g = Ground { living: Some(&living), ..f.ground() };
        let a = Ask { me, asker: f.player(), now: f.sim.now(), reg: lingua::marks::Register::Plain, g: &g, mentioned: &[] };
        let price = say(&need_price(&a).expect("coins in the purse"));
        assert!(price.contains("pay 5 coins for"), "{price}");
    }
}
