use super::*;
use world::{Params, Sheet, Skill};

fn person(trade: &str, wits: u8) -> world::Person {
    let mut p = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() }).people[0].clone();
    p.trade = trade.to_string();
    p.sheet = Sheet::new([5, 5, wits, 5, 5, 5, 5], [Skill::Speak, Skill::Read, Skill::Charm]);
    p
}

fn at(day: u32, minute: u16) -> When {
    When { day, minute }
}

fn profile() -> Profile {
    Profile::of(&person("keeper", 5))
}

/// One record of each kind, the last with a message that holds " | ".
fn samples() -> Vec<Mem> {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let heard_msg = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut m:can | n1 En addressee | n2 En #3 | n3 En asked").unwrap();
    let mut list = vec![
        trade(a, b, true, "Bread", 2, 7, at(4, 600), &p).unwrap(),
        talk(a, b, None, at(4, 601), &p).unwrap(),
        heard(a, b, &heard_msg, 80, at(4, 602), &p).unwrap(),
        sight(a, b, Some(PlaceId(9)), 2, true, at(4, 603), &p).unwrap(),
        sight(a, b, None, 1, true, at(4, 604), &p).unwrap(),
    ];
    // The kinds nothing fills yet, with a teller.
    for (kind, ev) in [(Kind::Deed, Ev::Told), (Kind::State, Ev::Saw), (Kind::Summary, Ev::Heard), (Kind::Decision, Ev::Did)] {
        let mut m = trade(a, b, false, "Axe", 1, 0, at(4, 700), &p).unwrap();
        m.kind = kind;
        m.fp = fingerprint(kind, 4, b"x");
        m.ev = ev;
        m.from = (ev == Ev::Told).then_some(PersonId(11));
        list.push(m);
    }
    list
}

#[test]
fn a_line_round_trips_for_every_kind_and_a_message_with_a_bar() {
    let list = samples();
    for kind in Kind::ALL {
        assert!(list.iter().any(|m| m.kind == kind), "no sample of {kind:?}");
        assert_eq!(Kind::parse(kind.name()), Some(kind));
    }
    for m in &list {
        let line = m.line();
        assert!(line.starts_with("UK-MEM-1|"), "{line}");
        assert!(!line.contains('\n'));
        assert_eq!(Mem::parse_line(&line).as_ref(), Ok(m), "{line}");
    }
    // The messages hold " | " between their nodes, so the reader split only eleven fields.
    assert!(list[0].line().splitn(12, '|').nth(11).unwrap().contains(" | "));
    assert!(Mem::parse_line("UK-MEM-1|sight").is_err());
    assert!(Mem::parse_line(&list[0].line().replace("UK-MEM-1", "UK-MEM-2")).is_err());
}

#[test]
fn older_arrivals_make_room_for_newer_ones() {
    let mut mem = Memory::new();
    let who = PersonId(1);
    for minute in 0..33 {
        mem.note_arrival(who, PlaceId(2), GameTime(minute * 60), &Profile::plain());
    }
    let records = mem.of(who);
    assert_eq!(records.len(), 32);
    assert_eq!(records.iter().map(|m| m.first).min(), Some(1));
    assert_eq!(records.iter().map(|m| m.first).max(), Some(32));
}

#[test]
fn the_same_happening_twice_is_one_record_and_another_day_is_a_new_one() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let mut mem = Memory::new();
    mem.note(a, talk(a, b, None, at(4, 600), &p).unwrap());
    mem.note(a, talk(a, b, None, at(4, 640), &p).unwrap());
    let held = mem.of(a);
    assert_eq!(held.len(), 1);
    assert_eq!((held[0].n, held[0].first, held[0].last), (2, 600, 640));
    mem.note(a, talk(a, b, None, at(5, 100), &p).unwrap());
    assert_eq!(mem.of(a).len(), 2, "another day, another record");
    assert_eq!(mem.of(PersonId(5)).len(), 0);
    assert_eq!(mem.people(), vec![a]);
    // A repeat of a sale adds its quantity and coins.
    mem.note(a, trade(a, b, true, "Bread", 2, 6, at(5, 300), &p).unwrap());
    mem.note(a, trade(a, b, true, "Bread", 3, 9, at(5, 320), &p).unwrap());
    let sale = mem.of(a).into_iter().find(|m| m.kind == Kind::Trade).unwrap().clone();
    assert_eq!((sale.n, sale.first, sale.last), (2, 300, 320));
    assert_eq!(amounts(&sale.msg), (5, 15), "{}", sale.msg.spell());
    // A repeat that is no arrival moves `last` and leaves `n`.
    mem.note(a, sight(a, b, None, 1, true, at(5, 400), &p).unwrap());
    mem.note(a, sight(a, b, None, 1, false, at(5, 405), &p).unwrap());
    let seen = mem.of(a).into_iter().find(|m| m.kind == Kind::Sight).unwrap().clone();
    assert_eq!((seen.n, seen.first, seen.last), (1, 400, 405));
}

#[test]
fn a_profile_keeps_longer_with_wits_and_a_keeper_notes_trade_more() {
    let (sharp, dull) = (Profile::of(&person("farmer", 9)), Profile::of(&person("farmer", 2)));
    assert!(sharp.keep[0] > dull.keep[0], "{sharp:?} {dull:?}");
    assert_eq!((sharp.keep[0], dull.keep[0]), (132, 76));
    let (keeper, farmer) = (Profile::of(&person("keeper", 5)), Profile::of(&person("farmer", 5)));
    assert!(keeper.gain[Kind::Trade as usize] > farmer.gain[Kind::Trade as usize]);
    assert_eq!(keeper.gain[Kind::Trade as usize] - farmer.gain[Kind::Trade as usize], 40);
    assert!(keeper.gain.iter().all(|g| *g >= 40));
}

#[test]
fn a_file_loads_back_and_the_hash_follows_the_records() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let mut mem = Memory::new();
    let mut empty = Hash64::new();
    mem.hash_into(&mut empty);
    for m in samples() {
        mem.note(a, m);
    }
    mem.note(b, talk(b, a, None, at(4, 650), &p).unwrap());
    let text = mem.file(a, "Nela Ash", 4);
    assert!(text.starts_with("UK-MEMFILE-1|3|Nela Ash|4\n"), "{text}");
    let mut other = Memory::new();
    assert_eq!(other.load(&text), Ok(a));
    assert_eq!(other.of(a), mem.of(a));
    assert!(other.load("UK-MEMFILE-1|3|x|4\nnonsense").is_err());
    assert!(other.load("hello").is_err());
    let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
    mem.hash_into(&mut h1);
    mem.clone().hash_into(&mut h2);
    assert_eq!(h1.finish(), h2.finish());
    assert_ne!(h1.finish(), empty.finish());
}

fn bread_cue() -> Cue {
    Cue { kinds: vec![Kind::Trade], other: Some(PersonId(5)), mentions: vec!["Bread"], ..Cue::default() }
}

#[test]
fn recall_is_sure_of_a_fresh_clear_record_thinks_of_an_old_dim_one_and_finds_nothing_in_an_empty_memory() {
    use lingua::english::lead::Recall;
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let mut mem = Memory::new();
    mem.note(a, trade(a, b, true, "Bread", 2, 4, at(4, 600), &p).unwrap());
    let fresh = mem.recall(a, &bread_cue(), at(4, 640), &p);
    assert!(fresh.confidence >= 80, "{fresh:?}");
    assert_eq!((recall_word(fresh.confidence, fresh.found), fresh.found, fresh.miss), (Recall::Sure, 1, 0));
    // The same record three days old, laid down with a clarity of 40.
    let mut dim = Memory::new();
    let mut m = trade(a, b, true, "Bread", 2, 4, at(4, 600), &p).unwrap();
    m.clarity = 40;
    dim.note(a, m);
    let old = dim.recall(a, &bread_cue(), at(7, 600), &p);
    assert_eq!(recall_word(old.confidence, old.found), Recall::Think, "{old:?}");
    assert!((30..60).contains(&old.confidence), "{old:?}");
    // Nothing held, a person with no record, and a cue that no record meets.
    let none = Memory::new().recall(a, &bread_cue(), at(4, 640), &p);
    assert_eq!((none.confidence, none.found, none.mem.is_none()), (0, 0, true));
    assert_eq!(recall_word(none.confidence, none.found), Recall::Nothing);
    assert_eq!(mem.recall(b, &bread_cue(), at(4, 640), &p).found, 0);
    let other = Cue { other: Some(PersonId(9)), ..bread_cue() };
    assert_eq!(mem.recall(a, &other, at(4, 640), &p).found, 0);
}

#[test]
fn a_loan_has_its_own_day_item_and_direction() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let mut mem = Memory::new();
    let now = at(4, 600);
    mem.note(a, trade(a, b, true, "Hammer", 1, 4, now, &p).unwrap());
    mem.note(a, loan(a, b, true, "Hammer", now, &p).unwrap());
    mem.note(b, loan(b, a, false, "Hammer", now, &p).unwrap());
    let count = |holder, other, ev, verb| {
        let cue = Cue { kinds: vec![Kind::Trade], ev: Some(ev), verb: Some(verb), other: Some(other),
            ..Cue::default() };
        mem.recall(holder, &cue, at(4, 610), &p).mem.map(|m| amounts(&m.msg))
    };
    assert_eq!(count(a, b, Ev::Did, "Sell"), Some((1, 4)));
    assert_eq!(count(a, b, Ev::Did, "Lend"), Some((1, 0)));
    assert_eq!(count(b, a, Ev::Got, "Lend"), Some((1, 0)));
    assert_eq!(count(b, a, Ev::Did, "Lend"), None);
    assert_eq!(count(a, b, Ev::Did, "Give"), None);
}

#[test]
fn trade_totals_respect_direction_and_exact_counts_before_ranking() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let mut mem = Memory::new();
    for (day, sold, qty, price) in [(3, true, 2, 4), (4, true, 1, 2), (4, false, 1, 1), (4, true, 2, 3)] {
        mem.note(a, trade(a, b, sold, "Bread", qty, price, at(day, 600), &p).unwrap());
    }
    let ask = |mem: &Memory, ev, qty, coins| {
        let cue = Cue { ev: Some(ev), quantity: Some(qty), coins, ..bread_cue() };
        mem.recall(a, &cue, at(4, 610), &p).mem.map(|m| (m.day, amounts(&m.msg)))
    };
    assert_eq!(ask(&mem, Ev::Did, 2, None), Some((3, (2, 4))));
    assert_eq!(ask(&mem, Ev::Did, 3, Some(5)), Some((4, (3, 5))));
    assert_eq!(ask(&mem, Ev::Did, 3, Some(4)), None);
    assert_eq!(ask(&mem, Ev::Did, 1, None), None);
    assert_eq!(ask(&mem, Ev::Got, 1, None), Some((4, (1, 1))));
}

#[test]
fn a_record_outside_a_hard_day_range_or_after_the_moment_is_not_found_and_a_missed_soft_cue_weighs_less() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let mut mem = Memory::new();
    mem.note(a, trade(a, b, true, "Bread", 2, 4, at(4, 600), &p).unwrap());
    let mut cue = bread_cue();
    cue.days = Some((5, 5));
    assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 0);
    cue.days = Some((4, 5));
    assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 1);
    cue.before = Some(at(4, 600));
    assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 0, "began at the moment, not before it");
    cue.before = Some(at(4, 601));
    assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 1);
    // A soft cue the record misses lowers the confidence but does not drop the record.
    let exact = mem.recall(a, &bread_cue(), at(4, 640), &p);
    let off = mem.recall(a, &Cue { mentions: vec!["Axe"], ..bread_cue() }, at(4, 640), &p);
    assert_eq!((off.found, off.miss), (1, 1));
    assert!(off.confidence < exact.confidence, "{off:?} {exact:?}");
    // The record's strength, not the clock alone, carries the weight: the decay table is linear between rows.
    assert_eq!((decay(0, 100), decay(60, 100), decay(90, 100), decay(12960, 100), decay(25920, 100)), (256, 252, 251, 13, 0));
    assert!(decay(4320, 76) < decay(4320, 132));
}

#[test]
fn low_wits_recalls_an_old_record_less_surely_than_high_wits() {
    let (a, b) = (PersonId(3), PersonId(5));
    let (sharp, dull) = (Profile::of(&person("keeper", 9)), Profile::of(&person("keeper", 2)));
    let mut note = |p: &Profile| {
        let mut mem = Memory::new();
        mem.note(a, trade(a, b, true, "Bread", 2, 4, at(4, 600), p).unwrap());
        mem.recall(a, &bread_cue(), at(7, 600), p).confidence
    };
    let (hi, lo) = (note(&sharp), note(&dull));
    assert!(lo < hi, "low wits {lo}, high wits {hi}");
}

#[test]
fn a_talk_writes_its_topic_only_when_it_has_one() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let plain = talk(a, b, None, at(4, 600), &p).unwrap();
    assert!(!plain.msg.spell().contains("Nx") && !plain.msg.spell().contains("topic"), "{}", plain.msg.spell());
    let about = talk(a, b, Some(Topic::Thing("Bread")), at(4, 600), &p).unwrap();
    assert!(about.msg.spell().contains("topic:") && about.msg.spell().contains("D Bread"), "{}", about.msg.spell());
    assert_eq!(about.fp, plain.fp, "one talk with the same person on a day");
    let mut mem = Memory::new();
    mem.note(a, about.clone());
    mem.note(a, plain);
    assert!(mem.of(a)[0].msg.spell().contains("D Bread"), "a repeat without a topic keeps the topic");
    let person = talk(a, b, Some(Topic::Person(PersonId(7))), at(4, 600), &p).unwrap();
    assert_eq!(topic_of(&heard_topic()), Some(Topic::Thing("Apple")));
    assert!(person.msg.spell().contains("n3 En P7"));
}

#[test]
fn a_talk_keeps_the_topic_of_the_later_minute_whichever_order_it_is_noted_in() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let late = talk(a, b, Some(Topic::Thing("Bread")), at(4, 610), &p).unwrap();
    let early = talk(a, b, Some(Topic::Thing("Apple")), at(4, 600), &p).unwrap();
    let bare = talk(a, b, None, at(4, 620), &p).unwrap();
    assert_eq!(late.fp, early.fp, "one talk with the same person on a day");
    let held = |order: &[&Mem]| {
        let mut mem = Memory::new();
        for m in order {
            mem.note(a, (*m).clone());
        }
        let rec = mem.of(a)[0];
        (rec.msg.spell(), rec.last, rec.n)
    };
    let forward = held(&[&early, &late]);
    let backward = held(&[&late, &early]);
    assert!(forward.0.contains("D Bread") && backward.0.contains("D Bread"), "{} / {}", forward.0, backward.0);
    assert_eq!(forward, backward, "the same record either way");
    // Repeated after the write: nothing flips.
    assert_eq!(held(&[&early, &late, &early, &late, &early]).0, forward.0);
    // A newer talk without a topic moves `last` but keeps the topic, in either order.
    for order in [[&early, &late, &bare], [&late, &early, &bare], [&late, &bare, &early]] {
        let (text, last, n) = held(&order);
        assert!(text.contains("D Bread"), "{text}");
        assert_eq!((last, n), (620, 3));
    }
    // A tie in the minute goes to the one noted last.
    let same = talk(a, b, Some(Topic::Thing("Apple")), at(4, 610), &p).unwrap();
    assert!(held(&[&late, &same]).0.contains("D Apple"));
}

#[test]
fn matching_lists_the_records_a_cue_admits_and_no_soft_cue_misses_newest_first() {
    let (a, p) = (PersonId(3), profile());
    let mut mem = Memory::new();
    for (who, day, minute, at) in [(5, 4, 600, Some(9)), (6, 4, 700, Some(9)), (7, 3, 500, Some(9)), (8, 4, 650, Some(2))] {
        mem.note(a, sight(a, PersonId(who), at.map(PlaceId), 1, true, When { day, minute }, &p).unwrap());
    }
    let themes = |cue: &Cue| mem.matching(a, cue).iter().map(|m| m.msg.spell()).map(|t| t.split("n2 En P").nth(1).unwrap().split(' ').next().unwrap().to_string()).collect::<Vec<_>>();
    let cue = Cue { kinds: vec![Kind::Sight], ..Cue::default() };
    assert_eq!(themes(&cue), ["6", "8", "5", "7"], "newest first");
    assert_eq!(themes(&Cue { places: vec![PlaceId(9)], ..cue.clone() }), ["6", "5", "7"], "a soft cue the record misses drops it");
    assert_eq!(themes(&Cue { days: Some((4, 4)), places: vec![PlaceId(9)], ..cue.clone() }), ["6", "5"]);
    assert_eq!(themes(&Cue { minutes: Some((0, 559)), ..cue.clone() }), ["7"]);
    assert!(mem.matching(PersonId(4), &cue).is_empty());
}

#[test]
fn a_request_heard_is_something_asked() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let request = Message::parse("mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 | n1 En speaker | n2 En #3").unwrap();
    let mut mem = Memory::new();
    mem.note(a, heard(a, b, &request, 80, at(4, 600), &p).unwrap());
    let asked = Cue { kinds: vec![Kind::Move], verb: Some("Ask"), ..Cue::default() };
    assert_eq!(mem.matching(a, &asked).len(), 1, "a request is found by the cue Ask");
    let told = Cue { kinds: vec![Kind::Move], verb: Some("Tell"), ..Cue::default() };
    assert!(mem.matching(a, &told).is_empty(), "a request is not a statement");
}

fn heard_topic() -> Message {
    Message::parse("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Apple").unwrap()
}

/// The three talks of one day with one person: Apple at 600, no topic at 620, Bread at 610.
fn three_talks(p: &Profile) -> [Mem; 3] {
    let (a, b) = (PersonId(3), PersonId(5));
    [
        talk(a, b, Some(Topic::Thing("Apple")), at(4, 600), p).unwrap(),
        talk(a, b, None, at(4, 620), p).unwrap(),
        talk(a, b, Some(Topic::Thing("Bread")), at(4, 610), p).unwrap(),
    ]
}

fn noted(order: &[&Mem]) -> Memory {
    let mut mem = Memory::new();
    for m in order {
        mem.note(PersonId(3), (*m).clone());
    }
    mem
}

fn hash_of(mem: &Memory) -> u64 {
    let mut h = Hash64::new();
    mem.hash_into(&mut h);
    h.finish()
}

#[test]
fn a_talk_is_the_same_record_in_all_six_orders_of_three_lines() {
    let p = profile();
    let t = three_talks(&p);
    let orders = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let mut first: Option<(Mem, u64)> = None;
    for o in orders {
        let mem = noted(&[&t[o[0]], &t[o[1]], &t[o[2]]]);
        let rec = mem.of(PersonId(3));
        assert_eq!(rec.len(), 1, "{o:?}");
        let rec = rec[0];
        assert!(rec.msg.spell().contains("D Bread"), "{o:?}: {}", rec.msg.spell());
        assert_eq!((rec.first, rec.last, rec.n), (600, 620, 3), "{o:?}");
        assert_eq!((rec.day, rec.kind, rec.ev), (4, Kind::Talk, Ev::Did), "{o:?}");
        let key = (rec.clone(), hash_of(&mem));
        assert_eq!(*first.get_or_insert(key.clone()), key, "{o:?}: the whole record and the hash do not depend on the order");
    }
}

#[test]
fn a_talk_with_a_topic_older_than_a_bare_one_survives_a_save_and_a_reload() {
    let p = profile();
    let t = three_talks(&p);
    // Apple at 600, then a bare talk at 620: the topic's minute differs from `last` and must be saved.
    let two = noted(&[&t[0], &t[1]]);
    let text = two.file(PersonId(3), "x", 4);
    let mut loaded = Memory::new();
    assert_eq!(loaded.load(&text), Ok(PersonId(3)));
    assert_eq!(hash_of(&loaded), hash_of(&two));
    assert_eq!(loaded.file(PersonId(3), "x", 4), text);
    // The third line, noted after the reload, gives what the three give without one.
    loaded.note(PersonId(3), t[2].clone());
    let direct = noted(&[&t[0], &t[1], &t[2]]);
    assert_eq!(loaded.of(PersonId(3)), direct.of(PersonId(3)));
    assert_eq!(hash_of(&loaded), hash_of(&direct));
    assert!(loaded.of(PersonId(3))[0].msg.spell().contains("D Bread"));
    // A file with a topic minute of no talk is refused whole.
    let bad = format!("{text}UK-MEMTOPIC-1|{:016x}|00:01\n", 12345u64);
    assert!(Memory::new().load(&bad).is_err());
    // Without a later bare talk nothing extra is written or hashed.
    let plain = noted(&[&t[0], &t[2]]);
    assert!(!plain.file(PersonId(3), "x", 4).contains("UK-MEMTOPIC"));
}

#[test]
fn the_two_directions_of_a_trade_stay_two_records_in_any_order() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let sold = trade(a, b, true, "Bread", 2, 4, at(4, 600), &p).unwrap();
    let bought = trade(a, b, false, "Bread", 1, 2, at(4, 610), &p).unwrap();
    for order in [[&sold, &bought], [&bought, &sold]] {
        let mem = noted(&order);
        let recs = mem.of(a);
        assert_eq!(recs.len(), 2);
        assert!(recs.iter().any(|r| r.ev == Ev::Did) && recs.iter().any(|r| r.ev == Ev::Got));
        assert!(recs.iter().all(|r| r.n == 1));
    }
}

/// The first sample's line with the agent role cut away: it still reads, but a sale without a seller means nothing.
fn invalid_line(m: &Mem) -> String {
    let line = m.line();
    let cut = line.replace(" agent:n1", "");
    assert_ne!(cut, line);
    let parts = cut.splitn(12, '|').collect::<Vec<_>>();
    let (_, text) = parts.split_at(11);
    assert!(Message::parse(text[0]).is_ok());
    assert!(Message::parse(text[0]).unwrap().validate().is_err());
    cut
}

#[test]
fn a_saved_line_that_reads_but_means_nothing_is_refused_and_the_old_records_stay() {
    let (a, b, p) = (PersonId(3), PersonId(5), profile());
    let good = trade(a, b, true, "Bread", 2, 7, at(4, 600), &p).unwrap();
    let mut mem = Memory::new();
    mem.note(a, good.clone());
    assert_eq!(Mem::parse_line(&good.line()).as_ref(), Ok(&good));
    let bad = invalid_line(&good);
    let err = Mem::parse_line(&bad).unwrap_err();
    assert!(err.starts_with("invalid message"), "{err}");
    // A file with one such line among valid ones is refused whole; the memory it was loaded into does not change.
    let text = format!("UK-MEMFILE-1|3|x|4\n{}\n{bad}\n", talk(a, b, None, at(4, 601), &p).unwrap().line());
    let mut loaded = Memory::new();
    loaded.note(a, good.clone());
    let before = hash_of(&loaded);
    assert!(loaded.load(&text).unwrap_err().contains("line 3"));
    assert_eq!(hash_of(&loaded), before);
    assert_eq!(loaded.of(a), vec![&good]);
    // A decision whose reason does not validate is refused the same way.
    let mut why = good.clone();
    why.kind = Kind::Decision;
    why.why = Some(good.msg.clone());
    let line = why.line();
    assert_eq!(Mem::parse_line(&line).as_ref(), Ok(&why));
    let cut = line.rfind(" agent:n1").unwrap();
    let broken = format!("{}{}", &line[..cut], &line[cut + " agent:n1".len()..]);
    assert!(Mem::parse_line(&broken).unwrap_err().starts_with("invalid reason"));
}

#[test]
fn recall_never_grows_with_age_and_reaches_nothing_at_the_retention_boundary_of_the_profile() {
    use lingua::english::lead::Recall;
    let (a, b) = (PersonId(3), PersonId(5));
    // The boundary is `decay`'s end, in minutes of age scaled by what the holder keeps (60 + 8 * Wits percent).
    let (dull, sharp) = (Profile::of(&person("keeper", 0)), Profile::of(&person("keeper", 9)));
    assert!(dull.keep[0] < sharp.keep[0]);
    let age_at = |profile: &Profile, scaled: u64| scaled * u64::from(profile.keep[0]) / 100;
    for p in [dull, sharp] {
        let mut mem = Memory::new();
        mem.note(a, trade(a, b, true, "Bread", 2, 4, at(1, 0), &p).unwrap());
        let day = |minutes: u64| at(1 + (minutes / 1440) as u32, (minutes % 1440) as u16);
        let mut last = 101u8;
        for scaled in [0, 1_440, 4_320, 12_960, 20_000, super::recall::DECAY_END - 1, super::recall::DECAY_END, super::recall::DECAY_END + 1_440] {
            let r = mem.recall(a, &bread_cue(), day(age_at(&p, scaled) + 1), &p);
            assert!(r.confidence <= last, "confidence rose with age at {scaled}: {r:?}");
            last = r.confidence;
            assert_eq!(r.found, 1, "the record is still found; only the confidence in it fades");
            if scaled >= super::recall::DECAY_END {
                assert_eq!(recall_word(r.confidence, r.found), Recall::Nothing, "at {scaled}: {r:?}");
            }
        }
        let young = mem.recall(a, &bread_cue(), day(age_at(&p, 1_440) + 1), &p);
        assert_ne!(recall_word(young.confidence, young.found), Recall::Nothing, "{young:?}");
    }
    // The same age is past the boundary for a dull holder and not for a sharp one.
    let (mut d, mut s) = (Memory::new(), Memory::new());
    d.note(a, trade(a, b, true, "Bread", 2, 4, at(1, 0), &dull).unwrap());
    s.note(a, trade(a, b, true, "Bread", 2, 4, at(1, 0), &sharp).unwrap());
    let same_age = at(1 + 15, 1);
    let (cd, cs) = (d.recall(a, &bread_cue(), same_age, &dull).confidence, s.recall(a, &bread_cue(), same_age, &sharp).confidence);
    assert!(cd < cs, "{cd} / {cs}");
}

#[test]
fn a_full_arrival_memory_drops_the_same_record_whatever_the_order_and_an_empty_one_holds_nothing() {
    let who = PersonId(1);
    let p = Profile::plain();
    assert!(Memory::new().of(who).is_empty());
    let mut empty = Memory::new();
    assert_eq!(empty.consolidate(who, 30, &p), 0);
    // Thirty-three arrivals at the same instant: the records differ only by place, so the oldest are tied and the lowest
    // fingerprint goes, whichever order they were noted in.
    let places: Vec<PlaceId> = (0..33).map(PlaceId).collect();
    let fill = |order: &[PlaceId]| {
        let mut mem = Memory::new();
        for place in order {
            mem.note_arrival(who, *place, GameTime(5 * 60), &p);
        }
        mem.of(who).iter().map(|m| m.fp).collect::<Vec<u64>>()
    };
    let forward = fill(&places);
    let mut reversed_order = places.clone();
    reversed_order.reverse();
    assert_eq!(forward.len(), 32);
    assert_eq!(forward, fill(&reversed_order), "the same survivors in any order");
    // The one that went is the lowest fingerprint of all thirty-three.
    let mut all = Memory::new();
    for place in &places[..32] {
        all.note_arrival(who, *place, GameTime(5 * 60), &p);
    }
    let mut every: Vec<u64> = all.of(who).iter().map(|m| m.fp).collect();
    let mut thirty_second = Memory::new();
    thirty_second.note_arrival(who, places[32], GameTime(5 * 60), &p);
    every.extend(thirty_second.of(who).iter().map(|m| m.fp));
    every.sort_unstable();
    assert_eq!(every.len(), 33);
    let mut kept = forward.clone();
    kept.sort_unstable();
    assert_eq!(kept, every[1..].to_vec());
}
