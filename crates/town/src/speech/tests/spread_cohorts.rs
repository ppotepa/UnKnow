//! Spread, competition, loss and replay of local forms (packet B07C).
//!
//! The pre-seeded customs of `Variants::new` are a baseline: nothing counts as spread unless it was heard in a line a
//! listener understood. Novel forms are held per person and per sense (`Variants::hear_form` and kin), and an item word
//! waits only for the sale of its own exchange.

use super::*;
use crate::repertoire::word_key;
use crate::variants::{
    Bound, Domain, FormKey, ITEM_WAIT, EXPOSE_STEP, FORM_COIN, FORM_FAIL_STEP, FORM_HEAR_DECAY, FORM_HEAR_STEP, FORM_IDLE_DAYS,
    FORM_IDLE_STEP, FORM_REINFORCE_STEP, MAX_BOUND, MAX_FORMS, REINFORCE_STEP,
};

fn ground<'a>(f: &'a Fix, stands: &[Stand]) -> Ground<'a> {
    Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: stands.to_vec(), quote: None, requests: &[] }
}

/// One line said from a stand, with the variants its speaker meant to carry; the id of the line and who it reached.
fn line(chat: &mut Chat, g: &Ground, from: Stand, to: Option<PersonId>, text: &str, lv: LineVar, at: GameTime) -> (u64, Vec<Delivery>) {
    chat.set_next_line_var(lv);
    let id = chat.fresh_id();
    let u = Utter { id, speaker: from.who, from, text: text.into(), volume: Volume::Say, to };
    (id, chat.say(u, at, g))
}

fn reached(d: &Delivery) -> bool {
    matches!(d.reach, Reach::Understood | Reach::Attentive | Reach::Responding)
}

fn iv(id: u8) -> Variant {
    Variant { domain: Domain::ItemWord, id }
}

fn digest(v: &Variants) -> u64 {
    let mut h = Hash64::new();
    v.hash_into(&mut h);
    h.finish()
}

/// A share is only a share of someone: with nobody eligible nothing was measured, which is not zero adoption.
#[derive(Debug, PartialEq, Eq)]
enum Measure {
    Unmeasured,
    Share { adopted: u32, eligible: u32 },
}

fn measure(adopted: u32, eligible: u32) -> Measure {
    if eligible == 0 { Measure::Unmeasured } else { Measure::Share { adopted, eligible } }
}

fn key(sense: u16, word: &str) -> FormKey {
    FormKey { sense, form: word_key(word) }
}

/// What a person holds of every form, apart from which form it is: weight, hearings, first teacher, line.
fn held(v: &Variants, p: PersonId) -> Vec<(i32, u16, u32, u64)> {
    v.forms_of(p).iter().map(|f| (f.say(), f.heard(), f.from, f.line)).collect()
}

// ---- customs through real lines ----

#[test]
fn a_greeting_form_reaches_c_only_through_two_delivered_lines_and_c_later_picks_it_in_a_new_line() {
    let mut f = Fix::new();
    let (mut chat, [a, b, c], _, stands) = variant_chat(&mut f);
    let v = (0..4).map(gv).find(|x| [a, b, c].iter().all(|p| chat.variants().weight(*p, *x) == 0)).expect("a form none of them holds");
    let baseline = [a, b, c].map(|p| chat.variants().snapshot(p));
    let at = |who: PersonId, stands: &[Stand]| stands.iter().find(|s| s.who == who).copied().unwrap();
    let now = f.sim.now();
    let mut lineage: Vec<(u64, PersonId, PersonId)> = Vec::new();
    // A says it to B; C is out of earshot.
    let g = ground(&f, &stands);
    let (l1, d1) = line(&mut chat, &g, at(a, &stands), Some(b), "Hello", LineVar { greeting: Some(v), item: None }, now);
    lineage.extend(d1.iter().filter(|d| reached(d)).map(|d| (l1, a, d.listener)));
    assert!(lineage.contains(&(l1, a, b)), "B understood the first line: {d1:?}");
    assert!(chat.variants().weight(b, v) > 0 && chat.variants().weight(c, v) == 0, "B has it, C has not");
    // Later B and C stand together, far from A: B says it to C.
    let mut apart = stands.clone();
    for (who, x) in [(b, 300), (c, 301)] {
        *apart.iter_mut().find(|s| s.who == who).unwrap() = Stand::outdoors(who, Pos::new(x, 300));
    }
    let g = ground(&f, &apart);
    let (l2, d2) = line(&mut chat, &g, at(b, &apart), Some(c), "Hello", LineVar { greeting: Some(v), item: None }, now.plus(30));
    lineage.extend(d2.iter().filter(|d| reached(d)).map(|d| (l2, b, d.listener)));
    assert!(lineage.contains(&(l2, b, c)), "C understood the second line: {d2:?}");
    assert!(chat.variants().weight(c, v) > 0, "C took it up");
    assert!(lineage.iter().all(|(_, from, to)| !(*from == a && *to == c)), "A never reached C: {lineage:?}");
    assert_eq!(chat.variants().weight(a, v), 0, "nothing came back to the first speaker");
    // B keeps saying it to C until it leads for C; the baseline said otherwise before.
    for k in 0..20u64 {
        line(&mut chat, &g, at(b, &apart), Some(c), "Hello", LineVar { greeting: Some(v), item: None }, now.plus(60 + 10 * k));
    }
    let rival = (0..4).map(gv).filter(|x| *x != v).map(|x| chat.variants().weight(c, x)).max().unwrap();
    assert!(chat.variants().weight(c, v) > rival, "the heard form leads for C: {} against {rival}", chat.variants().weight(c, v));
    assert_ne!(chat.variants().snapshot(c), baseline[2], "C's customs moved from the baseline only by what it heard");
    // C originates a fresh greeting plan: nothing quoted, no echo, only its own weights choose the form.
    let plan = lingua::say::Say::bare(Act::Greet).plan();
    assert_ne!(plan.register, Register::Curt);
    let mut chosen = Vec::new();
    for _ in 0..40 {
        chat.fresh_id();
        chosen.push(chat.vary(c, &plan).1.greeting);
    }
    assert!(chosen.contains(&Some(v)), "C says the form it was given: {chosen:?}");
}

#[test]
fn a_form_the_listener_did_not_read_is_not_taught() {
    let mut f = Fix::new();
    let (mut chat, [a, ..], me, stands) = variant_chat(&mut f);
    let item = (0..4).map(iv).find(|x| chat.variants().weight(a, *x) == 0).expect("an item word a does not hold");
    let greeting = (0..4).map(gv).find(|x| chat.variants().weight(a, *x) == 0).expect("a greeting a does not hold");
    let now = f.sim.now();
    let g = ground(&f, &stands);
    // An item word attached to a line that holds no such thing: understood, and nothing to teach.
    let (_, d) = line(&mut chat, &g, me, Some(a), "Hello", LineVar { greeting: None, item: Some(item) }, now);
    assert!(d.iter().any(|d| d.listener == a && reached(d)), "a understood the greeting: {d:?}");
    assert_eq!(chat.variants().weight(a, item), 0, "no thing read, no item word taken");
    assert!(chat.last_item.get(&a.0).is_none() && chat.variants().bound_item(a).is_none());
    // A greeting form attached to a line that read as a question.
    let (_, d) = line(&mut chat, &g, me, Some(a), "How much is bread?", LineVar { greeting: Some(greeting), item: None }, now.plus(20));
    assert!(d.iter().any(|d| d.listener == a && reached(d)), "a understood the question: {d:?}");
    assert_eq!(chat.variants().weight(a, greeting), 0, "no greeting read, no greeting form taken");
    // The item word on a line where the thing it varies was read.
    let (_, d) = line(&mut chat, &g, me, Some(a), "How much is timber?", LineVar { greeting: None, item: Some(item) }, now.plus(40));
    assert!(d.iter().any(|d| d.listener == a && reached(d)), "a understood the question about timber: {d:?}");
    assert_eq!(chat.variants().weight(a, item), EXPOSE_STEP, "the thing was read, so the word is taken up");
}

#[test]
fn a_later_unrelated_sale_does_not_reward_an_earlier_item_word() {
    let run = |wait: u64| {
        let mut f = Fix::new();
        let (mut chat, [a, ..], me, stands) = variant_chat(&mut f);
        let item = (0..4).map(iv).find(|x| chat.variants().weight(a, *x) == 0).expect("an item word a does not hold");
        let now = f.sim.now();
        let g = ground(&f, &stands);
        line(&mut chat, &g, me, Some(a), "How much is timber?", LineVar { greeting: None, item: Some(item) }, now);
        assert_eq!(chat.variants().weight(a, item), EXPOSE_STEP, "the word was taken up by a");
        assert!(chat.variants().bound_item(a).is_some_and(|b: Bound| b.variant == item), "and waits for its sale");
        // Some other line, then the sale.
        line(&mut chat, &g, me, None, "Nice day.", LineVar::default(), now.plus(wait));
        let before = chat.variants().weight(a, item);
        chat.note_trade_words([a, me.who], true, now.plus(wait));
        (before, chat.variants().weight(a, item))
    };
    let (before, after) = run(60);
    assert_eq!(after, before + REINFORCE_STEP, "the sale of the exchange pays its word");
    let (before, after) = run(ITEM_WAIT + 60);
    assert_eq!(after, before, "a sale long after pays nothing to a word of another exchange");
}

#[test]
fn the_waiting_item_word_is_taken_once_expires_and_stays_bounded() {
    let mut v = Variants::new(7, &[0, 0]);
    let p = PersonId(0);
    v.bind_item(p, iv(1), 5, 1000);
    v.bind_item(p, iv(2), 6, 1100);
    assert_eq!(v.bound_item(p), Some(Bound { person: 0, variant: iv(2), line: 6, at: 1100 }), "the newer word of one person replaces the older");
    assert_eq!(v.take_item(p, 1100 + ITEM_WAIT), Some(iv(2)));
    assert_eq!(v.take_item(p, 1100 + ITEM_WAIT), None, "one sale pays one word once");
    v.bind_item(p, iv(3), 7, 2000);
    assert_eq!(v.take_item(p, 2000 + ITEM_WAIT + 1), None, "too late");
    v.bind_item(p, iv(3), 8, 3000);
    assert_eq!(v.expire_items(3000 + ITEM_WAIT), Vec::<PersonId>::new());
    assert_eq!(v.expire_items(3000 + ITEM_WAIT + 1), vec![p]);
    for k in 0..(MAX_BOUND as u32 + 3) {
        v.bind_item(PersonId(k), iv(1), u64::from(k), 5000 + u64::from(k));
    }
    assert!(v.bound_item(PersonId(0)).is_none() && v.bound_item(PersonId(2)).is_none(), "the oldest waits went first");
    assert!(v.bound_item(PersonId(MAX_BOUND as u32 + 2)).is_some());
    assert_eq!((0..(MAX_BOUND as u32 + 3)).filter(|k| v.bound_item(PersonId(*k)).is_some()).count(), MAX_BOUND);
}

// ---- novel forms: competition, loss, recovery ----

#[test]
fn forms_of_one_sense_compete_and_other_senses_are_left_alone() {
    let mut v = Variants::new(7, &[0]);
    let p = PersonId(0);
    let (x, y, z) = (key(5, "crossbow"), key(5, "bowgun"), key(6, "barrel"));
    for line in [1, 2] {
        v.hear_form(p, x, PersonId(1), line, None, 0, true);
    }
    v.hear_form(p, z, PersonId(1), 3, None, 0, true);
    assert_eq!((v.form_weight(p, x), v.form_weight(p, z)), (2 * FORM_HEAR_STEP, FORM_HEAR_STEP));
    v.hear_form(p, y, PersonId(2), 4, None, 0, true);
    assert_eq!(v.form_weight(p, x), 2 * FORM_HEAR_STEP - FORM_HEAR_DECAY, "the matching competitor pays");
    assert_eq!(v.form_weight(p, z), FORM_HEAR_STEP, "another sense does not");
    assert_eq!(v.form_weight(p, y), FORM_HEAR_STEP);
    let (wx, wy) = (v.form_weight(p, x), v.form_weight(p, y));
    v.settle_form(p, x, true, 0);
    assert_eq!(v.form_weight(p, x), wx + FORM_REINFORCE_STEP);
    assert_eq!(v.form_weight(p, y), wy - FORM_HEAR_DECAY, "success takes from the competitor of its sense only");
    assert_eq!(v.form_weight(p, z), FORM_HEAR_STEP);
}

#[test]
fn a_failed_repair_costs_the_form_but_never_what_the_listener_understands() {
    let mut v = Variants::new(7, &[0]);
    let p = PersonId(0);
    let (x, y) = (key(5, "crossbow"), key(5, "bowgun"));
    v.hear_form(p, x, PersonId(1), 1, None, 0, true);
    v.hear_form(p, x, PersonId(1), 2, None, 0, true);
    v.hear_form(p, y, PersonId(2), 3, None, 0, true);
    let w = v.form_weight(p, x);
    v.settle_form(p, x, false, 1);
    assert_eq!(v.form_weight(p, x), w - FORM_FAIL_STEP);
    assert_eq!(v.form(p, x).unwrap().misses(), 1);
    for _ in 0..5 {
        v.settle_form(p, x, false, 1);
    }
    assert_eq!(v.form_weight(p, x), 0, "bounded below");
    assert!(v.understands_form(p, x) && v.form(p, x).unwrap().heard() == 2, "still understood, hearings kept");
    assert_eq!(v.choose_form(p, 5, 123), Some(y), "only the rival is still preferred");
    for _ in 0..3 {
        v.settle_form(p, y, false, 1);
    }
    assert_eq!(v.choose_form(p, 5, 123), None, "nothing preferred: the standard word is said");
    assert!(v.understands_form(p, y), "and both are still understood");
    v.settle_form(p, x, true, 2);
    assert_eq!(v.form(p, x).unwrap().misses(), 0, "a success clears the misses");
}

#[test]
fn idleness_costs_the_same_however_often_it_is_counted_and_a_renewed_contact_recovers_the_form() {
    let mut v = Variants::new(7, &[0]);
    let (p, x) = (PersonId(0), key(5, "crossbow"));
    for line in 1..=3 {
        v.hear_form(p, x, PersonId(1), line, Some(9), 0, true);
    }
    let start = v.form_weight(p, x);
    let mut daily = v.clone();
    for day in 1..=12 {
        daily.lapse_forms(day);
    }
    let mut once = v.clone();
    once.lapse_forms(12);
    assert_eq!(daily, once, "counting daily or once gives one state");
    assert_eq!(once.form_weight(p, x), start - (12 / FORM_IDLE_DAYS) as i32 * FORM_IDLE_STEP);
    let mut long = v.clone();
    long.lapse_forms(10_000);
    assert_eq!(long.form_weight(p, x), 0, "bounded below");
    assert!(long.understands_form(p, x) && long.form(p, x).unwrap().heard() == 3);
    assert_eq!(long.choose_form(p, 5, 7), None);
    // Renewed contact, from someone else: preferred again, the first teacher still the record of origin.
    assert!(long.hear_form(p, x, PersonId(2), 50, Some(9), 10_001, true));
    assert_eq!(long.form_weight(p, x), FORM_HEAR_STEP);
    assert_eq!(long.form(p, x).unwrap().from, 1);
    assert_eq!(long.choose_form(p, 5, 7), Some(x));
}

#[test]
fn the_forms_one_person_keeps_are_bounded_and_the_weakest_goes_the_same_way_each_run() {
    let run = || {
        let mut v = Variants::new(7, &[0]);
        let p = PersonId(0);
        for line in 1..=3 {
            v.hear_form(p, key(1, "strong"), PersonId(1), line, None, 0, true);
        }
        for k in 2..(MAX_FORMS as u16 + 6) {
            v.hear_form(p, FormKey { sense: k, form: u64::from(k) }, PersonId(1), u64::from(k), None, 0, true);
        }
        v
    };
    let (a, b) = (run(), run());
    assert_eq!(a, b);
    assert_eq!(digest(&a), digest(&b));
    let p = PersonId(0);
    assert_eq!(a.forms_of(p).len(), MAX_FORMS);
    assert!(a.form(p, key(1, "strong")).is_some(), "the form most said stays");
    assert!(a.form(p, FormKey { sense: 2, form: 2 }).is_none(), "the weakest went first");
    assert!(a.form(p, FormKey { sense: MAX_FORMS as u16 + 5, form: MAX_FORMS as u64 + 5 }).is_some(), "the newest stays");
}

// ---- cohorts ----

/// Six people with one start. Ten days alone, then person 0 says a form to people 1 to 3 (understood or not) and not to 4
/// and 5, then thirty more days alone. What was held right after the contact, and at the end.
fn cohort(form: FormKey, contact: Option<bool>) -> (Variants, Variants, Measure) {
    let mut v = Variants::new(7, &[0; 6]);
    v.lapse_forms(10);
    let mut eligible = 0;
    if let Some(understood) = contact {
        v.coin_form(PersonId(0), form, 100, Some(9), 10);
        for (k, listener) in (1..=3).enumerate() {
            eligible += u32::from(v.hear_form(PersonId(listener), form, PersonId(0), 101 + k as u64, Some(9), 10, understood));
        }
    }
    let after_contact = v.clone();
    let adopted = (1..=5).filter(|p| v.choose_form(PersonId(*p), form.sense, 0).is_some()).count() as u32;
    v.lapse_forms(40);
    (after_contact, v, measure(adopted, eligible))
}

#[test]
fn matched_cohorts_isolate_connect_one_speaker_isolate_again() {
    let (x, y) = (key(5, "crossbow"), key(5, "bowgun"));
    let (touched, ended, share) = cohort(x, Some(true));
    assert_eq!(share, Measure::Share { adopted: 3, eligible: 3 }, "the three who were reached prefer it, the two who were not do not");
    assert!(touched.forms_of(PersonId(4)).is_empty() && touched.forms_of(PersonId(5)).is_empty(), "the unreached hold nothing");
    // Alone again: the preference to say it is gone, the understanding is not.
    for p in 1..=3 {
        assert_eq!(ended.form_weight(PersonId(p), x), 0, "person {p}");
        assert!(ended.understands_form(PersonId(p), x), "person {p}");
    }
    // The twin that never met anyone: nothing held, and nothing measured, which is not 0%.
    let (none, none_end, share) = cohort(x, None);
    assert_eq!(share, Measure::Unmeasured);
    assert!((0..6).all(|p| none.forms_of(PersonId(p)).is_empty() && none_end.forms_of(PersonId(p)).is_empty()));
    assert_ne!(digest(&touched), digest(&none));
    // The twin whose words were lost on the way (the same lines, none understood): its listeners hold nothing, and nobody
    // was eligible, so nothing is measured.
    let (lost, lost_end, share) = cohort(x, Some(false));
    assert_eq!(share, Measure::Unmeasured, "nobody was reached: no listener was eligible");
    assert!((1..=3).all(|p| lost.forms_of(PersonId(p)).is_empty() && !lost_end.understands_form(PersonId(p), x)));
    // Counterbalanced: the other starting form gives the same pattern, whichever of the two it is.
    let (touched_y, ended_y, share_y) = cohort(y, Some(true));
    assert_eq!(share_y, Measure::Share { adopted: 3, eligible: 3 });
    for p in 0..6 {
        assert_eq!(held(&touched, PersonId(p)).len(), held(&touched_y, PersonId(p)).len());
        assert_eq!(held(&touched, PersonId(p)), held(&touched_y, PersonId(p)), "person {p} just after the contact");
        assert_eq!(held(&ended, PersonId(p)), held(&ended_y, PersonId(p)), "person {p} at the end");
    }
}

#[test]
fn a_form_travels_a_to_b_to_c_with_each_delivery_on_record_and_c_uses_it_in_its_own_new_line() {
    let mut v = Variants::new(7, &[0; 3]);
    let (a, b, c) = (PersonId(0), PersonId(1), PersonId(2));
    let form = key(7, "crossbow");
    v.coin_form(a, form, 1, Some(10), 1);
    assert!(!v.understands_form(c, form));
    assert!(v.hear_form(b, form, a, 2, Some(10), 1, true), "A to B");
    assert!(v.hear_form(c, form, b, 3, Some(10), 1, true), "B to C");
    let (fb, fc) = (v.form(b, form).unwrap(), v.form(c, form).unwrap());
    assert_eq!((fb.from, fb.line), (0, 2));
    assert_eq!((fc.from, fc.line), (1, 3), "C was taught by B, in the second delivered line");
    assert!(v.forms_of(c).iter().all(|f| f.from != a.0), "no line from A reached C");
    // Quoting, an echo of the line it came in, and the same referent are no independent use.
    let mut quoting = v.clone();
    assert!(!quoting.say_form(c, form, 4, Some(11), true, 2));
    assert!(quoting.form(c, form).unwrap().own.is_none());
    assert!(!v.clone().say_form(c, form, 3, Some(11), false, 2), "the line it was heard in");
    assert!(!v.clone().say_form(c, form, 4, Some(10), false, 2), "the referent it was taught with");
    assert!(!v.clone().say_form(c, form, 4, None, false, 2), "no referent at all");
    // Its own plan, a new line, a new referent.
    assert!(v.say_form(c, form, 4, Some(11), false, 2));
    assert_eq!(v.form(c, form).unwrap().own, Some((4, 11)));
    assert!(!v.say_form(c, form, 5, Some(12), false, 2), "only the first independent use is the record");
    assert_eq!(v.choose_form(c, 7, 99), Some(form));
    assert_eq!(v.form_weight(a, form), FORM_COIN, "the coiner kept its own weight");
}

// ---- state ----

#[test]
fn forms_and_waiting_words_are_in_the_digest_and_the_old_mode_holds_none() {
    let base = Variants::new(7, &[0, 0]);
    let mut with_form = base.clone();
    with_form.hear_form(PersonId(1), key(5, "crossbow"), PersonId(0), 1, None, 0, true);
    let mut with_wait = base.clone();
    with_wait.bind_item(PersonId(1), iv(1), 1, 10);
    assert_ne!(digest(&base), digest(&with_form));
    assert_ne!(digest(&base), digest(&with_wait));
    assert_ne!(digest(&with_form), digest(&with_wait));
    let mut off = Variants::off();
    assert!(!off.hear_form(PersonId(0), key(5, "crossbow"), PersonId(1), 1, None, 0, true));
    off.coin_form(PersonId(0), key(5, "crossbow"), 1, None, 0);
    off.settle_form(PersonId(0), key(5, "crossbow"), true, 0);
    off.lapse_forms(100);
    off.bind_item(PersonId(0), iv(1), 1, 10);
    assert_eq!(off, Variants::off());
    assert_eq!(digest(&off), digest(&Variants::off()));
    // The town's digest sees them, in organic mode only.
    let mut f = Fix::new();
    f.life.set_speech_mode(SpeechMode::Organic);
    f.say("Hello", Volume::Say, None);
    let h0 = f.life.hash();
    f.life.chat.variants.hear_form(PersonId(2), key(5, "crossbow"), PersonId(1), 1, None, 0, true);
    let h1 = f.life.hash();
    assert_ne!(h0, h1, "a form is in the town's digest");
    f.life.chat.variants.bind_item(PersonId(2), iv(1), 9, 10);
    assert_ne!(h1, f.life.hash(), "a waiting item word is in the town's digest");
    let mut old = Fix::new();
    old.say("Hello", Volume::Say, None);
    let o0 = old.life.hash();
    old.life.chat.variants.hear_form(PersonId(2), key(5, "crossbow"), PersonId(1), 1, None, 0, true);
    assert_eq!(o0, old.life.hash(), "old mode hashes none of it");
}

// ---- matched arms: two populations, one bridge (S3 investigation 3; O12.03, 06-08, 10, O11.09) ----

/// Two populations of three: 0-2 hold "crossbow", 3-5 hold "bowgun", each coined by 0 and by 3 at day 0 and heard by the other two
/// of its own. Thirty days alone. Then, with `bridge`, one line from 0 to 3 (understood or lost on the way).
/// What it returns is the state, and how many lines were an opportunity (a listener reached, understood or not) against how
/// many of the second population understand the first one's form.
fn arms(bridge: Option<bool>) -> (Variants, Measure) {
    let (fx, fy) = (key(5, "crossbow"), key(5, "bowgun"));
    let mut v = Variants::new(7, &[0; 6]);
    v.coin_form(PersonId(0), fx, 100, Some(9), 0);
    v.coin_form(PersonId(3), fy, 200, Some(19), 0);
    for (listener, line) in [(1, 101), (2, 102)] {
        assert!(v.hear_form(PersonId(listener), fx, PersonId(0), line, Some(9), 0, true));
    }
    for (listener, line) in [(4, 201), (5, 202)] {
        assert!(v.hear_form(PersonId(listener), fy, PersonId(3), line, Some(19), 0, true));
    }
    v.lapse_forms(30);
    let mut opportunities = 0;
    if let Some(understood) = bridge {
        // The listener was reached whether or not it understood: reaching is the opportunity, understanding is the outcome.
        opportunities += 1;
        v.hear_form(PersonId(3), fx, PersonId(0), 300, Some(9), 30, understood);
    }
    let adopted = (3..6).filter(|p| v.understands_form(PersonId(*p), fx)).count() as u32;
    (v, measure(adopted, opportunities))
}

#[test]
fn two_populations_diverge_alone_and_one_bridge_crosses_once_and_leaves_the_rest_of_the_second_arm_alone() {
    let (fx, fy) = (key(5, "crossbow"), key(5, "bowgun"));
    let (alone, share) = arms(None);
    assert_eq!(share, Measure::Unmeasured, "no bridge, no opportunity: nothing is measured, which is not 0%");
    // Each side holds and understands only its own form after thirty days, before any contact.
    for p in 0..3 {
        assert!(alone.understands_form(PersonId(p), fx) && !alone.understands_form(PersonId(p), fy), "person {p}");
        assert!(alone.understands_form(PersonId(p + 3), fy) && !alone.understands_form(PersonId(p + 3), fx), "person {}", p + 3);
    }
    assert_eq!(alone.form_weight(PersonId(1), fx), 0, "the hearers lost the pull to say it in thirty idle days");
    assert_eq!(alone.form_weight(PersonId(0), fx), FORM_COIN - 10 * FORM_IDLE_STEP, "the coiner kept the most");
    // The bridge: one line, one opportunity, one who understands it.
    let (bridged, share) = arms(Some(true));
    assert_eq!(share, Measure::Share { adopted: 1, eligible: 1 });
    assert_ne!(digest(&bridged), digest(&alone));
    assert!(bridged.understands_form(PersonId(3), fx) && !bridged.understands_form(PersonId(4), fx) && !bridged.understands_form(PersonId(5), fx));
    for p in [0, 1, 2, 4, 5] {
        assert_eq!(held(&bridged, PersonId(p)), held(&alone, PersonId(p)), "person {p} was not on the bridge and holds what it held");
    }
    // Understood is not preferred: B (person 3) has the form and still prefers its own custom, which lost a little to the competitor.
    assert_eq!(bridged.form_weight(PersonId(3), fx), FORM_HEAR_STEP);
    assert_eq!(bridged.form_weight(PersonId(3), fy), alone.form_weight(PersonId(3), fy) - FORM_HEAR_DECAY);
    assert!(bridged.form_weight(PersonId(3), fy) > bridged.form_weight(PersonId(3), fx));
    // The lost-word control: the same line, not understood, is the isolated twin to the last bit.
    let (lost, share) = arms(Some(false));
    assert_eq!(share, Measure::Share { adopted: 0, eligible: 1 }, "one listener was reached and understood nothing: measured, 0 of 1");
    assert_eq!(lost, alone);
}

#[test]
fn a_bridged_form_is_displaced_when_the_arm_is_alone_again_and_comes_back_with_its_first_teacher_on_record() {
    let (fx, fy) = (key(5, "crossbow"), key(5, "bowgun"));
    let (mut v, _) = arms(Some(true));
    let b = PersonId(3);
    // B passes it on to C (person 4), which was never reached by A: two deliveries, no line from 0 to 4.
    assert!(v.hear_form(PersonId(4), fx, b, 301, Some(9), 30, true));
    let at_c = v.form(PersonId(4), fx).expect("C holds it");
    assert_eq!((at_c.from, at_c.line), (3, 301), "C was taught by B");
    assert!(v.forms_of(PersonId(4)).iter().all(|f| f.from != 0), "nothing from A reached C");
    // C's own new line about another referent is its independent use; an echo of the line it heard is not.
    assert!(!v.clone().say_form(PersonId(4), fx, 301, Some(11), false, 31), "the line it was heard in");
    assert!(v.say_form(PersonId(4), fx, 400, Some(11), false, 31));
    assert_eq!(v.form(PersonId(4), fx).and_then(|f| f.own), Some((400, 11)));
    assert!(v.form(PersonId(5), fx).is_none(), "the third of the arm was never reached: no global table");
    // Alone again for nine days: the new form is displaced by B's own custom, though B still understands it.
    v.lapse_forms(39);
    assert_eq!(v.form_weight(b, fx), 0);
    assert!(v.form_weight(b, fy) > 0);
    assert!(v.understands_form(b, fx), "displaced is not forgotten");
    assert_eq!(v.choose_form(b, 5, 1), Some(fy), "only the old custom is still preferred");
    // Contact renewed from the first teacher: the form leads again, and its record of origin is still the first.
    assert!(v.hear_form(b, fx, PersonId(0), 500, Some(9), 39, true));
    assert!(v.form_weight(b, fx) > v.form_weight(b, fy), "{} against {}", v.form_weight(b, fx), v.form_weight(b, fy));
    let f = v.form(b, fx).expect("held");
    assert_eq!((f.from, f.line, f.heard()), (0, 300, 2));
}

#[test]
fn the_weakest_form_goes_first_by_weight_then_by_key_and_one_persons_forms_never_move_anothers() {
    let run = |fail_first: bool| {
        let mut v = Variants::new(7, &[0, 0]);
        let p = PersonId(0);
        // One heard form per sense, all equally strong, all heard once on the same day.
        for k in 1..=MAX_FORMS as u16 {
            v.hear_form(p, FormKey { sense: k, form: u64::from(k) }, PersonId(1), u64::from(k), None, 0, true);
        }
        if fail_first {
            // The form of sense 5 was heard three times and then failed to its floor: heard often, said never.
            for line in 100..102 {
                v.hear_form(p, FormKey { sense: 5, form: 5 }, PersonId(1), line, None, 0, true);
            }
            for _ in 0..8 {
                v.settle_form(p, FormKey { sense: 5, form: 5 }, false, 0);
            }
        }
        v.hear_form(p, FormKey { sense: 99, form: 99 }, PersonId(1), 200, None, 0, true);
        v
    };
    let tied = run(false);
    let p = PersonId(0);
    assert_eq!(tied.forms_of(p).len(), MAX_FORMS);
    assert!(tied.form(p, FormKey { sense: 1, form: 1 }).is_none(), "a tie goes by the lowest key");
    assert!(tied.form(p, FormKey { sense: 2, form: 2 }).is_some() && tied.form(p, FormKey { sense: 99, form: 99 }).is_some());
    let failed = run(true);
    assert_eq!(failed.forms_of(p).len(), MAX_FORMS);
    assert!(failed.form(p, FormKey { sense: 5, form: 5 }).is_none(), "a form said never goes before one said a little");
    assert!(failed.form(p, FormKey { sense: 1, form: 1 }).is_some());
    assert_eq!(run(true), failed, "the same history, the same eviction");
    // The other person held none of it and was moved by none of it.
    assert!(failed.forms_of(PersonId(1)).is_empty());
}
