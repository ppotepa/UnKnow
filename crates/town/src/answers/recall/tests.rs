use super::*;

#[test]
fn age_recall_uses_the_listener_relation_not_any_year_mention() {
    let pair = Pair { me: PersonId(1), asker: PersonId(2), resolve: &|_| None };
    let addressee = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 En asked",
    ).unwrap();
    let resolved = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En P1 | n2 En D Year | n3 En asked",
    ).unwrap();
    let other_person = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En P2 | n2 En D Year | n3 En asked",
    ).unwrap();
    let stated_years = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 Nu 2",
    ).unwrap();
    let another_year = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Year",
    ).unwrap();
    let mut past = addressee.clone();
    let mut negative = addressee.clone();
    let mut current = addressee.clone();
    if let Some(Node::Ev { attrs, .. }) = past.nodes.first_mut() {
        attrs.tense = Some((lingua::mcl::Tense::Past, None));
    }
    if let Some(Node::Ev { attrs, .. }) = negative.nodes.first_mut() {
        attrs.negative = true;
    }
    if let Some(Node::Ev { attrs, .. }) = current.nodes.first_mut() {
        attrs.tense = Some((lingua::mcl::Tense::Now, None));
    }
    let mut with_time = addressee.clone();
    let yesterday = NodeId(with_time.nodes.len() as u8);
    with_time.nodes.push(Node::En(Ent::Desc {
        concept: legend::concept("Yesterday").unwrap(),
        count: None,
        qualities: Vec::new(),
        of: None,
        given: true,
    }));
    if let Some(Node::Ev { roles, .. }) = with_time.nodes.first_mut() {
        roles.push((Role::Time, yesterday));
    }
    let mut wrong_addressee = addressee.clone();
    wrong_addressee.addressee = Ent::Person(2);

    assert!(asked_about_listener_age(pair, &addressee));
    assert!(asked_about_listener_age(pair, &current));
    assert!(asked_about_listener_age(pair, &resolved));
    assert!(!asked_about_listener_age(pair, &other_person));
    assert!(!asked_about_listener_age(pair, &stated_years));
    assert!(!asked_about_listener_age(pair, &past));
    assert!(!asked_about_listener_age(pair, &negative));
    assert!(!asked_about_listener_age(pair, &with_time));
    assert!(!asked_about_listener_age(pair, &wrong_addressee));
    assert!(!age_question(&another_year));
}

#[test]
fn repeating_an_age_question_keeps_the_memory_certainty() {
    let mut msg = Message::parse(
        "mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 En asked",
    ).unwrap();
    msg.speaker = Ent::Person(2);
    msg.addressee = Ent::Person(1);
    let rec = memory::Mem {
        kind: Kind::Move,
        fp: 1,
        day: 0,
        first: 0,
        last: 0,
        n: 1,
        strength: 255,
        clarity: 100,
        ev: memory::Ev::Heard,
        from: Some(PersonId(2)),
        msg,
        why: None,
    };

    assert_eq!(repeat_question(&rec, Certainty::Sure).as_deref(), Some("You asked me how old I am."));
    assert_eq!(repeat_question(&rec, Certainty::Think).as_deref(), Some("I think you asked me how old I am."));
}

#[test]
fn a_question_that_names_no_thing_is_said_back() {
    let rec = |text: &str| memory::Mem {
        kind: Kind::Move, fp: 1, day: 0, first: 0, last: 0, n: 1, strength: 255, clarity: 100, ev: memory::Ev::Heard,
        from: Some(PersonId(2)), msg: Message::parse(text).unwrap(), why: None,
    };
    let what_do = rec("mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked");
    assert_eq!(repeat_question(&what_do, Certainty::Sure).as_deref(), Some("You asked me what I do."));
    assert_eq!(repeat_question(&what_do, Certainty::Think).as_deref(), Some("I think you asked me what I do."));
    let where_be = rec("mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Go agent:n1 goal:n2 | n1 En addressee | n2 En asked");
    assert_eq!(repeat_question(&where_be, Certainty::Sure).as_deref(), Some("You asked me where I go."));
    // A question about a thing is still said by the topic, and one this cannot say is left alone.
    let thing = rec("mcl1 AskWh sp:P2 ad:P1 c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En asked | n2 En D Bread | n3 En D Today");
    assert!(question_said(&thing.msg).is_none());
}

/// The messages the reader makes of the lines of the packet (docs/lingua.md 19), as spelled.
const LINES: [(&str, bool); 35] = [
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En unknown", false),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En addressee", true),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En speaker | n2 En D Thing | n3 En D Yesterday", true),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En unknown | n3 En addressee", false),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En unknown | n3 En addressee", false),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En speaker | n3 En D Today", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En speaker | n3 En asked", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 place:n3 t:past | n1 En addressee | n2 En speaker | n3 En asked", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today", true),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En name:0 | n3 En D Today | names Alta", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En name:0 | n2 En asked | n3 En D Morning x1 given | names Alta", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En asked | n2 En D Market given | n3 En D Morning x1 given", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En asked | n2 En D Bread | n3 En D Today", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En asked | n3 En addressee", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En speaker | n2 En D Bread | n3 En asked", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 | n1 En speaker | n2 En unknown | n3 En asked", true),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 | n1 En speaker | n2 En addressee | n3 En unknown", true),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Owe agent:n1 patient:n2 | n1 En speaker | n2 En addressee", true),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En L3 | n3 En D Yesterday", true),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 a:hab | n1 En speaker | n2 En L3 | n3 En asked", true),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 | n1 En speaker | n2 En L3 | n3 En D Often", true),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En addressee | n2 En D Bread | n3 En speaker | n4 En D Yesterday", true),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 place:n3 time:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Well given | n4 En D Morning x1 given", true),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday", true),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En speaker | n2 En L3 | n3 En D Yesterday", true),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Bread x2 | n3 En addressee", true),
    // Not the memory's: who is known, what was said (no event), a statement of another event, a person seen by a third.
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En asked", false),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 En asked", false),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Bread | n2 Nu 2c", false),
    ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Apple", false),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En addressee", false),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En asked", false),
    ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 | n1 En addressee | n2 En L3 | n3 En D Often", false),
    ("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:past | n1 En asked | n2 En D Market given", false),
];

#[test]
fn the_questions_and_statements_of_the_past_are_the_memorys_and_the_rest_is_not() {
    for (text, memory) in LINES {
        let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        let pair = Pair { me: PersonId(1), asker: PersonId(2), resolve: &|_| Some(PersonId(3)) };
        assert_eq!(want(pair, &m).is_some(), memory, "{text}");
    }
}

#[test]
fn a_place_stands_in_a_sentence_and_coins_and_debts_are_said_whole() {
    assert_eq!(place_sentence("The Well", PlaceKind::Well), "the well");
    assert_eq!(place_sentence("The Ember Plow", PlaceKind::Tavern), "the Ember Plow");
    assert_eq!(place_sentence("Market Square", PlaceKind::Square), "Market Square");
    assert_eq!(coins_said(1), "1 coin");
    assert_eq!(coins_said(2), "2 coins");
    assert_eq!(owe_said(0), "No, you don't owe me anything.");
    assert_eq!(owe_said(3), "Yes, 3 coins.");
    assert_eq!(how_much(Recall::Sure, 2), "2 coins.");
    assert_eq!(how_much(Recall::Think, 1), "I think it was 1 coin.");
    assert_eq!(how_much(Recall::No, 0), "I don't remember.");
}

#[test]
fn a_sale_seen_from_the_buyer_is_a_purchase_with_no_seller() {
    let sale = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 amount:n4 t:past a:done | n1 En P3 | n2 En D Bread x1 | n3 En P5 | n4 Nu 2c").unwrap();
    let buy = as_purchase(&sale).unwrap();
    let text = buy.spell();
    assert!(text.contains("Ev Buy agent:") && !text.contains("P3") && text.contains("P5") && text.contains("Nu 2c"), "{text}");
    assert!(buy.validate().is_ok(), "{text}");
}

#[test]
fn a_question_in_the_perfect_asks_of_the_past() {
    let pair = Pair { me: PersonId(1), asker: PersonId(2), resolve: &|_| Some(PersonId(3)) };
    for text in [
        "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:now a:done | n1 En addressee | n2 En name:0 | names Alta",
        "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:now a:done | n1 En speaker | n2 En D Wood | n3 En addressee",
        "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Owe agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En D Thing | n3 En addressee",
    ] {
        let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert!(want(pair, &m).is_some(), "{text}");
    }
}

#[test]
fn quoted_name_keeps_speaker() {
    let (me, asker, stranger) = (PersonId(1), PersonId(2), PersonId(3));
    let who = Pair { me, asker, resolve: &|_| None };
    let q = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Say agent:n1 recipient:n2 time:n3 topic:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Earlier x1 | n4 Ev Be theme:n5 quality:n6 t:past a:state | n5 En D Name of:n1 given | n6 En asked").unwrap();
    q.validate().unwrap();
    let w = want(who, &q).unwrap();
    assert!(w.first && w.shape == Shape::QuotedName && w.mentions == [legend::concept("Name").unwrap()]);
    for wrong in [q.spell().replace("of:n1", "of:n2"), q.spell().replace("n1 En speaker", "n1 En P3"),
                  q.spell().replace("n2 En addressee", "n2 En P3")] {
        assert!(want(who, &Message::parse(&wrong).unwrap()).is_none(), "{wrong}");
    }
    let heard = |listener, speaker, name, minute| {
        let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n3 t:now a:state | n1 En D Name of:n2 given | n2 En speaker | n3 En name:0 | names {name}")).unwrap();
        memory::heard(listener, speaker, &m, 100, When { day: 1, minute }, &Profile::plain()).unwrap()
    };
    let old = heard(me, asker, "Ruth", 20);
    let corrected = heard(me, asker, "Benny", 21);
    let other = heard(me, stranger, "Sam", 19);
    let elsewhere = heard(stranger, asker, "Lee", 18);
    let mut wrong = heard(me, asker, "May", 17);
    wrong.msg.nodes[2] = Node::En(Ent::Addressee);
    let mut unrelated = old.clone();
    unrelated.msg = Message::parse("mcl1 Assert sp:P2 ad:P1 c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Happy").unwrap();
    let records = [&wrong, &other, &corrected, &unrelated, &elsewhere, &old];
    assert_eq!(spoken_name(me, asker, true, &records).map(|(r, v)| (r.fp, v)), Some((old.fp, "Ruth")));
    assert_eq!(spoken_name(me, asker, false, &records).map(|(r, v)| (r.fp, v)), Some((corrected.fp, "Benny")));
    assert!(spoken_name(me, asker, false, &[&wrong, &other, &elsewhere, &unrelated]).is_none());
    assert!(spoken_name(me, asker, true, &[]).is_none());
    let tie = heard(me, asker, "Pat", 20);
    assert!(spoken_name(me, asker, true, &[&old, &tie, &corrected]).is_none());
    assert!(spoken_name(me, asker, false, &[&tie, &old]).is_none());
}
