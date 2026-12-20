//! A save damaged in one field after it was read is refused whole, with the check that names the field; the refusal
//! leaves nothing behind (the replay is rebuilt for each try) and the intact save still resumes to the same file.

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::Session;

fn intact() -> Save {
    let o = opts("rules", "off", false, true);
    let mut s = Session::new(&params(1, Scenario::Town), &o, false).unwrap();
    for c in [say(at(0, 7, 30, 0), None, "Good day. Any news?"), say(at(0, 8, 0, 0), None, "Thank you.")] {
        s.input(c);
    }
    s.advance_to(at(0, 9, 0, 0));
    s.save()
}

fn refusal(save: &Save) -> String {
    match resume(save, false) {
        Err(e) => e,
        Ok(_) => panic!("a damaged save was resumed"),
    }
}

#[test]
fn a_save_damaged_in_one_field_is_refused_whole_by_the_check_of_that_field() {
    let save = intact();
    let file = save.encode();
    let mut cases: Vec<(&str, Save, &str)> = Vec::new();
    let mut c = save.clone();
    c.world ^= 1;
    cases.push(("world", c, "world mismatch"));
    let mut c = save.clone();
    c.events.0 += 1;
    cases.push(("event count", c, "printed events differ"));
    let mut c = save.clone();
    c.events.1 ^= 1;
    cases.push(("event digest", c, "printed events differ"));
    let mut c = save.clone();
    c.state ^= 1;
    cases.push(("state", c, "state hash mismatch"));
    let mut c = save.clone();
    c.ledger ^= 1;
    cases.push(("ledger", c, "ledger digest mismatch"));
    let mut c = save.clone();
    c.terrain ^= 1;
    cases.push(("terrain", c, "terrain digest mismatch"));
    let mut c = save.clone();
    c.minds.push('x');
    cases.push(("minds", c, "incompatible minds configuration"));
    let mut c = save.clone();
    c.engine = "headless-0".to_string();
    cases.push(("engine", c, "incompatible engine version"));
    assert!(!cases.is_empty());
    for (field, damaged, reason) in &cases {
        let first = refusal(damaged);
        assert!(first.contains(reason), "{field}: {first}");
        assert_eq!(refusal(damaged), first, "{field}: the same refusal twice, so the failed try left nothing behind");
    }
    let again = resume(&save, false).expect("the intact save still resumes after the refusals");
    assert_eq!(again.save().encode(), file, "the resumed file is the saved file, byte for byte");
}
