//! 6S2: each act of the row has a reply and can be started.
use super::*;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;

fn started(row: Row) -> Line {
    start(row, &Topic::bread(), Register::Plain)
}

#[test]
fn every_act_of_the_row_can_be_started() {
    assert_eq!(Row::ALL.len(), 24);
    for row in Row::ALL {
        let l = started(row);
        assert_eq!(l.message.validate(), Ok(()), "{row:?}");
        assert_eq!(l.message.act, row.act(), "{row:?}");
        let text = l.text(&|_| None).unwrap_or_else(|| panic!("{row:?} has no words: {}", l.message.spell()));
        println!("start {row:?}: {text}");
    }
}

#[test]
fn a_started_line_is_the_act_row_of_it() {
    // The act of a message names the first row of its MCL act; Complain and Explain are told by their content.
    for row in Row::ALL {
        let got = Row::of(&started(row).message);
        let want = match row {
            Row::Assign | Row::Delegate => Row::Order,
            Row::Recommend => Row::Advise,
            Row::Recall | Row::Retell => Row::Report,
            r => r,
        };
        let want = if row == Row::Describe || row == Row::Complain || row == Row::Explain { row } else { want };
        assert_eq!(got, Some(want), "{row:?}: {}", started(row).message.spell());
    }
}

fn stances() -> Vec<Stance> {
    let mut v = vec![Stance::open()];
    v.push(Stance { willing: 10, trust: 10, ..Stance::open() });
    v.push(Stance { authority: true, willing: 10, able: false, ..Stance::open() });
    for holds in [Holds::True, Holds::False] {
        v.push(Stance { holds, ..Stance::open() });
        v.push(Stance { holds, trust: 10, ..Stance::open() });
    }
    v.push(Stance { name: None, willing: 90, ..Stance::open() });
    v
}

#[test]
fn every_act_of_the_row_has_a_reply() {
    for row in Row::ALL {
        let heard = started(row).message;
        for st in stances() {
            let r = reply(&heard, &st, Register::Plain).unwrap_or_else(|| panic!("{row:?} has no reply"));
            assert_eq!(r.message.validate(), Ok(()), "{row:?} {st:?}");
            let text = r.text(&|_| None).unwrap_or_else(|| panic!("{row:?} reply has no words: {}", r.message.spell()));
            println!("{row:?} ({}/{} {:?} auth={} able={}): {text}", st.willing, st.trust, st.holds, st.authority, st.able);
        }
    }
}

#[test]
fn what_a_mind_answers_follows_how_it_stands() {
    let act = |row: Row, st: Stance| reply(&started(row).message, &st, Register::Plain).unwrap().message.act;
    let open = Stance::open();
    // an order: obeyed, refused without standing or will, or called impossible
    assert_eq!(act(Row::Order, open.clone()), Act::Accept);
    assert_eq!(act(Row::Order, Stance { willing: 10, ..open.clone() }), Act::Refuse);
    assert_eq!(act(Row::Order, Stance { willing: 10, authority: true, ..open.clone() }), Act::Accept);
    assert_eq!(act(Row::Order, Stance { able: false, ..open.clone() }), Act::Deny);
    assert_eq!(act(Row::Delegate, Stance { willing: 10, ..open.clone() }), Act::Refuse);
    assert_eq!(act(Row::Forbid, Stance { willing: 10, ..open.clone() }), Act::Refuse);
    assert_eq!(act(Row::Permit, open.clone()), Act::Thank);
    assert_eq!(act(Row::Advise, Stance { trust: 10, ..open.clone() }), Act::AskIf);
    assert_eq!(act(Row::Recommend, open.clone()), Act::Thank);
    assert_eq!(act(Row::Complain, open.clone()), Act::Apologise);
    assert_eq!(act(Row::Praise, open.clone()), Act::Thank);
    assert_eq!(act(Row::Comfort, open.clone()), Act::Thank);
    assert_eq!(act(Row::Deny, Stance { holds: Holds::True, ..open.clone() }), Act::Insist);
    assert_eq!(act(Row::Doubt, Stance { holds: Holds::True, ..open.clone() }), Act::Confirm);
    assert_eq!(act(Row::Verify, Stance { holds: Holds::True, ..open.clone() }), Act::Confirm);
    assert_eq!(act(Row::Verify, Stance { holds: Holds::False, ..open.clone() }), Act::Deny);
    let unknown = reply(&started(Row::Verify).message, &open, Register::Plain).unwrap().message;
    assert_eq!((unknown.act, unknown.certainty), (Act::Assert, Certainty::DontKnow));
    assert_eq!(act(Row::Report, Stance { trust: 10, ..open.clone() }), Act::AskIf);
    assert_eq!(act(Row::Retell, open.clone()), Act::Thank);
    assert_eq!(act(Row::Correct, Stance { holds: Holds::False, ..open.clone() }), Act::Insist);
    assert_eq!(act(Row::Suggest, open.clone()), Act::Accept);
    assert_eq!(act(Row::Suggest, Stance { willing: 20, ..open.clone() }), Act::Refuse);
    assert_eq!(act(Row::Cancel, open.clone()), Act::Accept);
    assert_eq!(act(Row::Introduce, open.clone()), Act::Introduce);
    assert_eq!(act(Row::Introduce, Stance { name: None, ..open }), Act::Greet);
}

#[test]
fn an_introduction_is_given_back_with_the_minds_own_name() {
    let t = reply(&started(Row::Introduce).message, &Stance::open(), Register::Plain).unwrap().text(&|_| None).unwrap();
    assert!(t.contains("Yora"), "{t}");
}

#[test]
fn the_acts_the_reader_reads_back() {
    // Which acts the reader gives back from the words (the gate of 5L9 says the same for all acts).
    let cx = LanguageContext::everything();
    let (mut back, mut told_apart) = (Vec::new(), Vec::new());
    let mut lines: Vec<(String, Row, Message)> = Vec::new();
    for row in Row::ALL {
        let l = started(row);
        lines.push((l.text(&|_| None).unwrap(), row, l.message));
    }
    for rep in Row::ALL.iter().flat_map(|row| {
        let h = started(*row).message;
        reply(&h, &Stance::open(), Register::Plain).map(|r| (*row, r))
    }) {
        lines.push((rep.1.text(&|_| None).unwrap(), rep.0, rep.1.message));
    }
    for (text, row, m) in &lines {
        let heard = tongue().analyze(text, &cx).readings.into_iter().next().map(|r| tongue().heard(&r).0);
        match heard {
            Some(h) if h.act == m.act => back.push((*row, text.clone())),
            Some(h) => told_apart.push(format!("{row:?} \"{text}\": said {:?}, read {:?}", m.act, h.act)),
            None => told_apart.push(format!("{row:?} \"{text}\": no reading")),
        }
    }
    println!("read back with the same act: {}; not: {}", back.len(), told_apart.len());
    for t in &told_apart {
        println!("  {t}");
    }
    assert!(!back.is_empty());
}
