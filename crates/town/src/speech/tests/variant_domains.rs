//! Which domains of speech vary, and the ten-minute boundary of the item word that waits for a sale (cards F208, F210, R5.1 S2.5).

use super::*;
use crate::variants::{Domain, ITEM_WAIT, EXPOSE_STEP, REINFORCE_STEP};
use lingua::english::say::Say;
use lingua::english::{Act, Register};

fn ground<'a>(f: &'a Fix, stands: &[Stand]) -> Ground<'a> {
    Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.to_vec(), quote: None, requests: &[] }
}

fn said_with(chat: &mut Chat, g: &Ground, from: Stand, to: PersonId, text: &str, lv: LineVar, at: GameTime) {
    chat.set_next_line_var(lv);
    let id = chat.fresh_id();
    let u = Utter { id, speaker: from.who, from, text: text.into(), volume: Volume::Say, to: Some(to) };
    chat.say(u, at, g);
}

#[test]
fn only_a_greeting_and_an_item_word_vary_and_nothing_varies_while_variants_are_off() {
    let who = PersonId(0);
    let greet = Say::bare(Act::Greet).plan();
    let curt = Say::bare(Act::Greet).register(Register::Curt).plan();
    let pardon = Say::bare(Act::Clarify).plan();
    let price = Say::new(Act::Assert, Concept::Cost).thing(Np::Bare(Concept::Bread)).coins(2).plan();

    let off = Chat::new();
    for plan in [&greet, &price, &pardon] {
        let (_, lv) = off.vary(who, plan);
        assert_eq!((lv.greeting, lv.item), (None, None), "variants off: no form is chosen");
    }

    let mut on = Chat::new();
    on.set_variants(Variants::new(7, &[0, 0]));
    let mut chosen = 0;
    let (_, lv) = on.vary(who, &greet);
    assert!(lv.greeting.is_some_and(|v| v.domain == Domain::Greeting) && lv.item.is_none());
    chosen += 1;
    let (_, lv) = on.vary(who, &price);
    assert!(lv.item.is_some_and(|v| v.domain == Domain::ItemWord) && lv.greeting.is_none());
    chosen += 1;
    // A curt greeting and a bare "Pardon?" carry no variant: seeded customs are not invented for them.
    for plan in [&curt, &pardon] {
        let (_, lv) = on.vary(who, plan);
        assert_eq!((lv.greeting, lv.item), (None, None));
    }
    assert_eq!(chosen, 2, "the selection matched both varying domains");
}

#[test]
fn an_item_word_is_paid_by_a_sale_one_second_before_the_wait_ends_and_at_its_end_and_not_one_second_after() {
    let run = |wait: u64| {
        let mut f = Fix::new();
        let (mut chat, [a, ..], me, stands) = variant_chat(&mut f);
        let item = (0..4).map(|id| Variant { domain: Domain::ItemWord, id }).find(|x| chat.variants().weight(a, *x) == 0).expect("an item word a does not hold");
        let now = f.sim.now();
        let g = ground(&f, &stands);
        said_with(&mut chat, &g, me, a, "How much is timber?", LineVar { greeting: None, item: Some(item) }, now);
        assert_eq!(chat.variants().weight(a, item), EXPOSE_STEP, "the word was taken up");
        chat.note_trade_words([a, me.who], true, now.plus(wait));
        chat.variants().weight(a, item) - EXPOSE_STEP
    };
    assert_eq!(run(ITEM_WAIT - 1), REINFORCE_STEP, "one second before the end the sale still pays");
    assert_eq!(run(ITEM_WAIT), REINFORCE_STEP, "at the end of the wait it still pays");
    assert_eq!(run(ITEM_WAIT + 1), 0, "one second after it pays nothing");
}
