// Included at the end of `news::tests` (it uses its `town()` fixture). Card D04: the amount of coins reaches the
// words of a theft, a gift and a need, for one coin and for many, and an ordinary item carries no number.

fn coin_theft(by: PersonId, from: PersonId, coins: u16) -> Gist {
    Gist::new("Steal").agent(Who::Person(by)).patient(Who::Person(from)).thing(Stuff::Coins(coins)).on(Moment::Day(DAY - 1))
}

#[test]
fn a_theft_of_coins_keeps_its_amount_seen_heard_of_and_told() {
    // Seen: narrated as a taking, with the number of coins.
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, coin_theft(bran, mara, 5), 95, Evidence::Witnessed, None, 0);
    let said = t.tell(me, asker, Want::News);
    assert!(said.contains("took") && !said.contains("stole") && said.contains("five coins"), "{said}");
    // Heard of: the claim's own word, with the number.
    let mut t = town();
    t.hold(me, coin_theft(bran, mara, 5), 95, Evidence::Hearsay, None, 2);
    let said = t.tell(me, asker, Want::News);
    assert!(said.starts_with("I heard that") && said.contains("stole") && said.contains("five coins"), "{said}");
    // Told by a named person: the teller is that person, the amount stays.
    let mut t = town();
    t.hold(me, coin_theft(bran, asker, 3), 70, Evidence::Told, Some(mara), 1);
    let said = t.tell(me, asker, Want::News);
    assert!(said.starts_with(&format!("{} said that", t.name(mara))) && said.contains("three coins"), "{said}");
}

#[test]
fn one_coin_is_not_said_in_the_plural_and_many_are() {
    let mut one = town();
    let (me, asker, bran, mara) = one.ids();
    one.hold(me, coin_theft(bran, mara, 1), 95, Evidence::Hearsay, None, 2);
    let said = one.tell(me, asker, Want::News);
    assert!(said.contains("coin") && !said.contains("coins"), "{said}");
    let mut many = town();
    many.hold(me, coin_theft(bran, mara, 4), 95, Evidence::Hearsay, None, 2);
    let said = many.tell(me, asker, Want::News);
    assert!(said.contains("four coins"), "{said}");
}

#[test]
fn a_stolen_item_says_no_number_whatever_the_view() {
    for evidence in [Evidence::Witnessed, Evidence::Hearsay] {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        t.hold(me, theft(bran, mara, DAY - 1), 95, evidence, None, 2);
        let said = t.tell(me, asker, Want::News);
        assert!(said.contains("bread") && !said.chars().any(|c| c.is_ascii_digit()), "{said}");
        for number in ["one ", "two ", "three ", "four ", "five "] {
            assert!(!said.contains(number), "{said}");
        }
    }
}

#[test]
fn a_need_of_coins_keeps_its_amount() {
    let mut t = town();
    let (me, asker, yora, _) = t.ids();
    t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Coins(3)).on(Moment::Day(DAY - 1)), 95, Evidence::Witnessed, None, 0);
    let said = t.tell(me, asker, Want::Help);
    assert_eq!(said, format!("{} needs three coins.", t.name(yora)));
}
