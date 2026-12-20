//! Tests of the spelling of operations and of the stored record.

use super::*;

#[test]
fn the_spelling_holds_what_rules_reads_and_nothing_else() {
    let soc = trusted_by_all(Some(YOU));
    let m = mv(Act::Tell, Tone::Plain, Some(theft(TOM)));
    let mut tension = calm(5);
    let s = facing(&soc, EDDA, m, Outcome::Yields, &mut tension);
    let line = s.spell(&N);
    assert!(!line.contains('\n') && line.starts_with("SIT edda "), "{line}");
    assert!(line.contains("standing(you):") && line.contains("move:tell") && line.contains("topic:steal(agent:tom patient:ada thing:4-coins place:at(p1) time:d0)"), "{line}");
    // Fields Rules does not read leave the readable policy fields alone.
    let mut same = s.clone();
    same.sheet = Sheet::new([9; 7], [Skill::Grit, Skill::Lore, Skill::Guile]);
    same.view = 33;
    same.weight = Weight { power: 5, resistance: 9 };
    same.toward.familiarity = 3;
    assert_eq!(same.spell(&N), line);
    // Each field it does read changes it.
    type Edit = Box<dyn Fn(&mut Situation)>;
    let edits: Vec<Edit> = vec![
        Box::new(|s| s.me = TOM),
        Box::new(|s| s.temperament.warmth = Unit::from_percent(5)),
        Box::new(|s| s.tension.suspicion = Unit::from_percent(77)),
        Box::new(|s| s.toward.trust = -9),
        Box::new(|s| s.met = !s.met),
        Box::new(|s| s.mv.act = Act::Ask),
        Box::new(|s| s.mv.topic = None),
        Box::new(|s| s.reading.honest = !s.reading.honest),
        Box::new(|s| s.outcome = Outcome::Hardens),
        Box::new(|s| s.about = None),
        Box::new(|s| s.bears.push(saw(&theft(YOU)).into())),
        Box::new(|s| s.mood = tense(70)),
        Box::new(|s| s.earshot.push(TOM)),
        Box::new(|s| s.overheard = !s.overheard),
        Box::new(|s| s.heard = None),
        Box::new(|s| s.place = PlaceId(9)),
        Box::new(|s| s.today += 1),
        Box::new(|s| s.deal = Some(Deal { seller: YOU, buyer: EDDA, item: world::items::Item::Bread, count: 1, coins: 2 })),
        Box::new(|s| s.stock = 7),
        Box::new(|s| s.wants = !s.wants),
        Box::new(|s| s.purse += 1),
        Box::new(|s| s.rank = 3),
    ];
    for (i, edit) in edits.iter().enumerate() {
        let mut t = s.clone();
        edit(&mut t);
        assert_ne!(t.spell(&N), line, "edit {i}");
    }
}

#[test]
fn versioned_policy_records_keep_tone_levers_ids_and_phase() {
    let soc = society(3);
    let plain_move = mv(Act::Ask, Tone::Plain, Some(theft(TOM)));
    let warm_move = mv(Act::Ask, Tone::Warm, Some(theft(TOM)));
    let plain = facing(&soc, EDDA, plain_move, Outcome::Yields, &mut calm(3));
    let warm = facing(&soc, EDDA, warm_move, Outcome::Yields, &mut calm(3));
    let plain_ops = Rules.decide(&plain);
    let warm_ops = Rules.decide(&warm);
    let p = record_phase(&plain, &N, &plain_ops, RecordPhase::Decide);
    let w = record_phase(&warm, &N, &warm_ops, RecordPhase::Decide);
    assert_ne!(p, w);
    assert!(p.contains("P2|phase=decide|me=1|actor=0|target=1"));
    assert!(p.contains("tone:plain levers:"));
    assert!(w.contains("tone:warm levers:"));
    let (decoded, phase, recorded_ops) = decode_record_phase(&p).unwrap();
    assert_eq!(decoded, plain);
    assert_eq!(phase, RecordPhase::Decide);
    assert_eq!(recorded_ops, plain_ops);
    assert_eq!(replay_record_phase(&p), Some(plain_ops));
    let (decoded_warm, _, _) = decode_record_phase(&w).unwrap();
    assert_eq!(decoded_warm, warm);
    assert_eq!(replay_record_phase(&w), Some(warm_ops));

    let mut speaker = plain.clone();
    speaker.me = speaker.mv.actor;
    let react_a_ops = Rules.react(&speaker, Some(Act::Tell));
    let react_b_ops = Rules.react(&speaker, Some(Act::Refuse));
    let react_a = record_phase(&speaker, &N, &react_a_ops, RecordPhase::React(Some(Act::Tell)));
    let react_b = record_phase(&speaker, &N, &react_b_ops, RecordPhase::React(Some(Act::Refuse)));
    assert_ne!(react_a, react_b);
    assert!(react_a.contains("P2|phase=react:"));
    assert_eq!(replay_record_phase(&react_a), Some(react_a_ops));
    assert_eq!(replay_record_phase(&react_b), Some(react_b_ops));
    assert!(decode_record_phase(&p.replace("P2|", "P3|" )).is_none());
    assert!(decode_record_phase(&format!("{p}{p}")).is_none());
    let raw = p.lines().find(|line| line.starts_with("P2|")).unwrap();
    let bad_warmth = raw.replace(&format!("|warmth={}|", plain.temperament.warmth.0), &format!("|warmth={}|", plain.temperament.warmth.0.wrapping_add(1)));
    assert!(decode_record_phase(&bad_warmth).is_none());
    assert!(decode_record_phase(&raw.replace("|ops=", "|unknown=0|ops=")).is_none());
    assert!(decode_record_phase(&raw.replace("|me=1|", "|me=01|")).is_none());
    assert!(decode_record_phase(&raw.replace(&format!("|rank={}|", plain.rank), "|rank=255|")).is_none());
    assert!(decode_record_phase(&raw.replace("|levers=", "|levers=99," )).is_none());
    assert!(decode_record_phase(&raw.replace("|sheet=5,5,5,5,5,5,5;", "|sheet=99,5,5,5,5,5,5;" )).is_none());
    let toward = plain.toward;
    assert!(decode_record_phase(&raw.replace(&format!("|toward={},{},{}|", toward.familiarity, toward.liking, toward.trust), "|toward=101,0,0|")).is_none());
    assert!(decode_record_phase(&raw.replace("|actor=0|target=1|", "|actor=1|target=1|")).is_none());
    assert!(decode_record_phase(&raw.replace("|ops=", "|ops=99")).is_none());
}

#[test]
fn every_operation_and_enum_tag_roundtrips_losslessly() {
    let soc = society(3);
    let move_ = mv(Act::Ask, Tone::Warm, Some(theft(TOM)));
    let s = facing(&soc, EDDA, move_, Outcome::Yields, &mut calm(3));
    let c = theft(TOM);
    let mut ops = vec![
        Op::say(Act::Vouch, Tone::Sly, Some(&c)),
        Op::tell(EDDA, YOU, &c.clone()),
        Op::believe(EDDA, &c.clone(), -30),
        Op::Relate { from: EDDA, to: YOU, bond: Bond::Trust, by: 20 },
        Op::Tense { who: EDDA, strand: Strand::Suspicion, by: -15 },
        Op::rumour(&c.clone(), 12),
        Op::remember(EDDA, &c.clone()),
        Op::End,
        Op::Give { from: EDDA, to: YOU, item: Item::Bread, n: 1 },
        Op::Pay { from: YOU, to: EDDA, n: 4 },
        Op::Use { who: EDDA, item: Item::Draught },
        Op::Practise { who: EDDA, skill: Skill::Charm },
        Op::Wound { who: EDDA, by: 40 },
        Op::Take { who: EDDA, item: Item::Meat, n: 4 },
        Op::Store { from: EDDA, item: Item::Hide, n: 2, at: PlaceId(0) },
    ];
    for bond in [Bond::Familiarity, Bond::Liking, Bond::Trust] {
        ops.push(Op::Relate { from: EDDA, to: YOU, bond, by: 1 });
    }
    for strand in [Strand::Anxiety, Strand::Irritability, Strand::Suspicion] {
        ops.push(Op::Tense { who: EDDA, strand, by: 1 });
    }
    for item in Item::ALL { ops.push(Op::Use { who: EDDA, item }); }
    for skill in Skill::ALL { ops.push(Op::Practise { who: EDDA, skill }); }
    let line = record_phase(&s, &N, &ops, RecordPhase::Decide);
    let (_, _, decoded) = decode_record_phase(&line).unwrap();
    assert_eq!(decoded, ops);

    for (i, act) in Act::ALL.into_iter().enumerate() { assert_eq!(act as usize, i); }
    for (i, item) in Item::ALL.into_iter().enumerate() { assert_eq!(item as usize, i); }
    for (i, skill) in Skill::ALL.into_iter().enumerate() { assert_eq!(skill as usize, i); }
    for (i, evidence) in [Evidence::Hearsay, Evidence::Told, Evidence::Witnessed, Evidence::Own].into_iter().enumerate() { assert_eq!(evidence as usize, i); }
    for (i, tone) in [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly].into_iter().enumerate() { assert_eq!(tone as usize, i); }
    for (i, outcome) in [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens].into_iter().enumerate() { assert_eq!(outcome as usize, i); }
    for (i, bond) in [Bond::Familiarity, Bond::Liking, Bond::Trust].into_iter().enumerate() { assert_eq!(bond as usize, i); }
    for (i, strand) in [Strand::Anxiety, Strand::Irritability, Strand::Suspicion].into_iter().enumerate() { assert_eq!(strand as usize, i); }
    for act in Act::ALL {
        for tone in [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly] {
            let mut input = s.clone();
            input.mv.act = act;
            input.mv.tone = tone;
            input.reading = read(&input.mv, false, 0);
            let encoded = record_phase(&input, &N, &[], RecordPhase::Decide);
            assert_eq!(decode_record_phase(&encoded).unwrap().0, input, "act={act:?} tone={tone:?}");
        }
    }
    for outcome in [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens] {
        let mut input = s.clone();
        input.outcome = outcome;
        let encoded = record_phase(&input, &N, &[], RecordPhase::Decide);
        assert_eq!(decode_record_phase(&encoded).unwrap().0, input);
    }
    for evidence in [Evidence::Hearsay, Evidence::Told, Evidence::Witnessed, Evidence::Own] {
        let mut input = s.clone();
        let mut belief = saw(&c);
        belief.evidence = evidence;
        input.bears.push(belief.into());
        let encoded = record_phase(&input, &N, &[], RecordPhase::Decide);
        assert_eq!(decode_record_phase(&encoded).unwrap().0, input);
    }
}

#[test]
fn a_record_is_the_situation_then_the_operations() {
    let soc = trusted_by_all(Some(YOU));
    let mut tension = calm(5);
    let s = facing(&soc, EDDA, mv(Act::Tell, Tone::Warm, Some(theft(TOM))), Outcome::Yields, &mut tension);
    let ops = Rules.decide(&s);
    let text = record(&s, &ops, &N);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], s.spell(&N));
    assert_eq!(lines.len(), ops.len() + 1);
    assert!(lines[1..].iter().zip(&ops).all(|(l, o)| *l == format!("  {}", o.spell(&N))));
    eprintln!("{text}");
}
