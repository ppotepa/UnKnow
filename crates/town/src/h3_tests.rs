use crate::test_tongue::tongue;
fn h3_counter() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(grammar_on());
    f
}

fn h3_host_coins(f: &Fix) -> u32 {
    f.life.living().unwrap().ledger.coins(crate::ledger::Account::Person(f.host))
}

#[test]
fn h3_seller_says_stock_and_price_and_can_sell() {
    let mut f = h3_counter();
    let before = h3_host_coins(&f);
    assert_eq!(asked(&mut f, "Do you have bread?"), "I have eight loaves. The bread costs 2 coins.");
    let answer = asked(&mut f, "I'll take it.");
    assert_eq!(h3_host_coins(&f), before + 2, "{answer}");
}

#[test]
fn h3_with_intent_off_the_seller_only_says_stock() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { intent: false, ..grammar_on() });
    assert_eq!(asked(&mut f, "Do you have bread?"), "I have eight loaves.");
}

#[test]
fn h3_quantity_after_a_price_buys_that_many() {
    let mut f = h3_counter();
    let before = h3_host_coins(&f);
    let price = asked(&mut f, "How much is the bread?");
    let sale = asked(&mut f, "I'll take two.");
    assert_eq!(h3_host_coins(&f), before + 4, "{price} | {sale}");
}

#[test]
fn h3_coins_after_price_are_an_offer() {
    let mut f = h3_counter();
    let price = asked(&mut f, "How much is the bread?");
    let sale = tell_host(&mut f, "I'll give you one coin.");
    assert!(!sale.is_empty() && sale.iter().all(|s| s.plan.utt.act != Act::Thank), "{price} | {sale:?}");
    assert_eq!(f.life.chat().counters().promises, 0);
}

#[test]
fn h3_coins_without_price_are_a_promise() {
    let mut f = h3_counter();
    let said = tell_host(&mut f, "I'll give you one coin.");
    assert!(said.iter().any(|s| s.plan.utt.act == Act::Thank), "{said:?}");
}

#[test]
fn h3_wares_include_what_the_host_sells() {
    let mut f = h3_counter();
    let said = asked(&mut f, "What do you sell?");
    assert!(said.contains("bread"), "{said}");
}

#[test]
fn h3_count_question_answers_with_stock() {
    let mut f = h3_counter();
    let said = asked(&mut f, "How many loaves do you have?");
    assert!(said.contains("eight") && !said.contains("Do you want"), "{said}");
}

#[test]
fn h3_the_host_does_not_sell_what_they_lack() {
    let mut f = h3_counter();
    assert_eq!(asked(&mut f, "Do you sell lamps?"), "I don't have lamps.");
}

#[test]
fn h3_when_there_are_no_jobs_the_host_says_so() {
    let mut f = h3_counter();
    assert!(asked(&mut f, "Any jobs?").ends_with("I don't know of any jobs right now."));
}

#[test]
fn h3_who_needs_help_agrees_with_work_answer() {
    let mut f = h3_counter();
    let world = f.sim.world();
    let absent = world.people.iter().find(|p| {
        p.id != f.host && world.people.iter().any(|o| o.work == p.work && o.id != p.id && o.id != f.host)
    }).expect("two other workers share a workplace");
    f.sim.avoid(absent.id, absent.work, f.sim.now().day() + 1);
    let work = asked(&mut f, "I need work.");
    let help = asked(&mut f, "Who needs help?");
    assert!(work.ends_with(" needs help."), "{work}");
    assert_eq!(work.strip_prefix("I see. "), Some(help.as_str()));
}

#[test]
fn h3_stock_question_for_more_than_is_held_opens_no_quote() {
    let mut f = h3_counter();
    let before = h3_host_coins(&f);
    let stock = asked(&mut f, "Do you have ten loaves?");
    assert!(!stock.contains("cost"), "{stock}");
    let _ = asked(&mut f, "I'll take it.");
    assert_eq!(h3_host_coins(&f), before);
}

#[test]
fn h3_coins_promised_for_tomorrow_stay_a_promise_when_a_price_is_open() {
    let mut f = h3_counter();
    let before = h3_host_coins(&f);
    let price = asked(&mut f, "How much is the bread?");
    let said = tell_host(&mut f, "I'll give you two coins tomorrow.");
    assert!(said.iter().any(|s| s.plan.utt.act == Act::Thank), "{price} | {said:?}");
    assert_eq!(f.life.chat().counters().promises, 1);
    assert_eq!(h3_host_coins(&f), before);
}

#[test]
fn h3_farmer_still_answers_about_work_when_listening_is_low() {
    let f = h3_counter();
    let farmer = f.sim.world().people.iter().find(|p| p.trade == "farmer").unwrap().id;
    let ground = Ground {
        sim: &f.sim, soc: &f.soc, living: f.life.living(), projects: &f.life.projects,
        stands: resident_stands(&f.sim), quote: None, requests: &[],
    };
    let trade = reply::Trade { organic: true, intent: true, listening: Some(20), ..reply::Trade::OLD };
    for line in ["Any jobs?", "Do you have any work for me?"] {
        let read = tongue().analyze(line, &LanguageContext::everything());
        let mut ctx = Context::new(0);
        ctx.next_turn(f.visitor);
        let turn = reply::respond(farmer, &read, &mut ctx, &ground, f.sim.now(), 0, &trade).unwrap();
        let plan = turn.plan();
        assert!(plan.utt.content.as_ref().is_some_and(|c| c.neg && matches!(c.pred, Concept::Know | Concept::Have)), "{line}: {plan:?}");
    }
}
