use super::*;

/// Everyone says the lamp here: it is a concept the reader understands that a villager does not say by default.
fn cx() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.knows.push(Concept::Lamp);
    cx.says.push(Concept::Lamp);
    cx
}

fn lamp(attrs: &[Attr]) -> Known {
    Known { kind: Concept::Lamp, attrs: attrs.to_vec() }
}

fn axe(attrs: &[Attr]) -> Known {
    Known { kind: Concept::Axe, attrs: attrs.to_vec() }
}

fn q(quality: Quality) -> Attr {
    Attr::Quality(quality)
}

fn owner(name: &str) -> Attr {
    Attr::Owner(name.to_string())
}

#[test]
fn one_quality_that_the_other_lamp_lacks_names_the_lamp_in_ordinary_words() {
    let subject = lamp(&[q(Quality::Red), q(Quality::Old)]);
    let other = lamp(&[q(Quality::Old)]);
    let name = describe(&subject, &[other], &cx(), &[]).expect("a name");
    assert_eq!((name.phrase.as_str(), name.kind, name.told.as_slice()), ("the red lamp", Concept::Lamp, &[q(Quality::Red)][..]));
    // the first fact that tells it apart is used, in the order the namer knows them
    let other = lamp(&[q(Quality::Red)]);
    let name = describe(&subject, &[other], &cx(), &[]).expect("a name");
    assert_eq!(name.phrase, "the old lamp");
}

#[test]
fn the_owner_is_said_after_the_qualities_have_failed_and_two_facts_come_after_one() {
    // both axes are red: the quality does not tell them apart, the owner does
    let mine = axe(&[q(Quality::Red), owner("Hera")]);
    let name = describe(&mine, &[axe(&[q(Quality::Red), owner("Tom")])], &cx(), &[]).expect("a name");
    assert_eq!((name.phrase.as_str(), name.told.as_slice()), ("Hera's axe", &[owner("Hera")][..]));
    // one fact does not do: the red one is shared with Tom's and Hera's other axe is old; the two together do
    let rivals = [axe(&[q(Quality::Red), owner("Tom")]), axe(&[q(Quality::Old), owner("Hera")])];
    let name = describe(&mine, &rivals, &cx(), &[]).expect("a name");
    assert_eq!(name.phrase, "Hera's red axe");
    assert_eq!(name.told.len(), MOST_FACTS);
}

#[test]
fn a_thing_no_fact_of_the_namer_tells_from_another_gets_no_name() {
    let twin = lamp(&[q(Quality::Red)]);
    assert_eq!(describe(&twin, &[twin.clone()], &cx(), &[]), Err(Refusal::Ambiguous));
    // a namer who knows nothing of it, or only what is no thing's own look, cannot tell it apart
    assert_eq!(describe(&lamp(&[]), &[lamp(&[q(Quality::Red)])], &cx(), &[]), Err(Refusal::Ambiguous));
    assert_eq!(describe(&lamp(&[q(Quality::Ready)]), &[lamp(&[])], &cx(), &[]), Err(Refusal::Ambiguous));
    // three facts would be needed, and a name says two at most
    let rivals = [lamp(&[q(Quality::Red), q(Quality::Old)]), lamp(&[q(Quality::Red), q(Quality::Big)]), lamp(&[q(Quality::Old), q(Quality::Big)])];
    assert_eq!(describe(&lamp(&[q(Quality::Red), q(Quality::Old), q(Quality::Big)]), &rivals, &cx(), &[]), Err(Refusal::Ambiguous));
}

#[test]
fn a_thing_alone_of_its_kind_needs_no_name() {
    assert_eq!(describe(&lamp(&[q(Quality::Red)]), &[axe(&[q(Quality::Red)])], &cx(), &[]), Err(Refusal::Unneeded));
    assert_eq!(describe(&lamp(&[q(Quality::Red)]), &[], &cx(), &[]), Err(Refusal::Unneeded));
}

#[test]
fn a_name_that_is_taken_is_not_made_again() {
    let (subject, other) = (lamp(&[q(Quality::Red)]), lamp(&[]));
    assert_eq!(describe(&subject, &[other.clone()], &cx(), &["The Red Lamp"]), Err(Refusal::Collides("the red lamp".to_string())));
    // a word the person was taught counts as taken, and a name that is not the phrase does not
    let mut taught = cx();
    taught.coined.push(("the red lamp".to_string(), Concept::Lamp));
    assert_eq!(describe(&subject, &[other.clone()], &taught, &[]), Err(Refusal::Collides("the red lamp".to_string())));
    assert!(describe(&subject, &[other], &cx(), &["Hera", "Mara"]).is_ok());
}

#[test]
fn a_kind_the_person_cannot_say_or_no_kind_of_thing_is_no_parent() {
    let (subject, other) = (lamp(&[q(Quality::Red)]), lamp(&[]));
    let mut mute = cx();
    mute.says.retain(|c| *c != Concept::Lamp);
    assert_eq!(describe(&subject, &[other], &mute, &[]), Err(Refusal::UnsupportedKind(Concept::Lamp)));
    // a day is no kind of thing a new name hangs on
    let day = Known { kind: Concept::Today, attrs: vec![q(Quality::Old)] };
    assert_eq!(describe(&day, &[day.clone()], &cx(), &[]), Err(Refusal::UnsupportedKind(Concept::Today)));
}

#[test]
fn a_fact_the_namer_does_not_have_is_an_invented_fact_and_a_name_never_says_one() {
    let known = lamp(&[q(Quality::Red), owner("Hera")]);
    assert_eq!(support(&known, &[q(Quality::Red), owner("hera")]), Ok(()));
    assert_eq!(support(&known, &[q(Quality::Red), q(Quality::Old)]), Err(Refusal::Invented(q(Quality::Old))));
    assert_eq!(support(&known, &[owner("Tom")]), Err(Refusal::Invented(owner("Tom"))));
    // whatever name is made says only facts the namer has
    let name = describe(&known, &[lamp(&[q(Quality::Old)]), lamp(&[owner("Tom")])], &cx(), &[]).expect("a name");
    assert!(!name.told.is_empty());
    assert_eq!(support(&known, &name.told), Ok(()));
}
