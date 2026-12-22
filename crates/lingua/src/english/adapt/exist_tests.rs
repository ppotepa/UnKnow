//! A statement of existence with an indefinite subject is said with "there" (packet S3, the writer's addition).

use super::*;
use crate::english::{speech, LanguageContext, Variation};

fn said(body: &str) -> Option<String> {
    let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
    speech::realize_message(&m, Register::Plain, &LanguageContext::everything(), Variation::default(), 0).map(|r| r.text)
}

#[test]
fn an_indefinite_subject_exists_with_there_in_its_number() {
    assert_eq!(said("n0 Ev Exist agent:n1 | n1 En D Mill").as_deref(), Some("There is a mill."));
    assert_eq!(said("n0 Ev Exist agent:n1 | n1 En D Farm").as_deref(), Some("There is a farm."));
    assert_eq!(said("n0 Ev Exist agent:n1 neg | n1 En D Mill").as_deref(), Some("There is no mill."));
    assert_eq!(said("n0 Ev Exist agent:n1 place:n2 | n1 En K Wolf | n2 En D Forest given").as_deref(), Some("There are wolves in the forest."));
}

#[test]
fn a_definite_subject_keeps_the_verb() {
    assert_eq!(said("n0 Ev Exist agent:n1 | n1 En D Mill given").as_deref(), Some("The mill exists."));
    assert_eq!(said("n0 Ev Exist agent:n1 neg | n1 En D Mill given").as_deref(), Some("The mill doesn't exist."));
}
