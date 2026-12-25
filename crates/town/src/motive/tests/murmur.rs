//! What residents say besides asking (packet M4): hunger asks, mutters, news, hearsay, greetings, repeats.

use super::*;

mod slow {
    use super::*;

    /// Packet 2S8 (hunger asks): a hungry resident asks each person once a day, skips one believed
    /// to hold none, and when everyone near has been asked makes no new ask until the next day.
    #[test]
    fn hunger_asks_each_person_once_a_day() {
        let mut f = Fix::new(&[crate::living::Without::Food]);
        let other = f.other;
        for _ in 0..6 {
            f.run(24 * 60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.morning(&mut cx);
        }
        let n = f.sim.world().people.len() as u32;
        let cook = (0..n).map(PersonId).find(|&p| p != other && f.life.living().expect("living").hunger(p) >= HUNGRY).expect("someone is hungry");
        assert!(f.life.living().expect("living").hunger(cook) >= HUNGRY, "the cook is hungry");
        // What the neighbours told in the days before (no bread) is forgotten here: this test is about the day's asks, not the beliefs.
        let believe_bread = |f: &mut Fix| {
            let now = f.sim.now();
            for p in (0..n).map(PersonId).filter(|&p| p != cook) {
                f.soc.minds.observe_state(cook, person_key(Stuff::Loaf, p), 2, now, now, Stability::Mutable);
            }
        };
        believe_bread(&mut f);
        let asks = |f: &mut Fix| candidates_beside(f, cook, other).into_iter().filter(|c| c.kind == CandKind::ExpressNeed && c.motive == Motive::Hunger && c.target != SpeechTarget::Open).collect::<Vec<_>>();
        let mut asked = Vec::new();
        for _ in 0..40 {
            let Some(c) = asks(&mut f).into_iter().next() else { break };
            assert!(!asked.contains(&c.target), "{:?} was asked twice today: {asked:?}", c.target);
            asked.push(c.target);
            let now = f.sim.now();
            f.life.chat.motives_mut().said(cook, &c, 1, now);
        }
        assert!(!asked.is_empty() && asks(&mut f).is_empty(), "everyone refused: no new ask today: {asked:?}");
        let now = f.sim.now();
        assert!(f.life.chat().motives().outcomes().iter().any(|o| o.who == cook && o.kind == Stuff::Loaf && o.ending == Ending::Unmet && o.at.day() == now.day()));
        // The next day each may be asked again.
        f.run(24 * 60);
        believe_bread(&mut f);
        assert!(!asks(&mut f).is_empty(), "a new day lifts it");
    }

    #[test]
    fn hunger_ask_goes_to_one_believed_to_hold_bread_and_skips_one_believed_empty() {
        let mut f = Fix::new(&[crate::living::Without::Food]);
        let other = f.other;
        for _ in 0..6 {
            f.run(24 * 60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.morning(&mut cx);
        }
        let n = f.sim.world().people.len() as u32;
        let cook = (0..n).map(PersonId).find(|&p| p != other && f.life.living().expect("living").hunger(p) >= HUNGRY).expect("someone is hungry");
        let now = f.sim.now();
        let ask_of = |f: &mut Fix| candidates_beside(f, cook, other).into_iter().find(|c| c.kind == CandKind::ExpressNeed && c.motive == Motive::Hunger && c.target != SpeechTarget::Open).map(|c| c.target);
        f.soc.minds.observe_state(cook, person_key(Stuff::Loaf, other), 0, now, now, Stability::Mutable);
        assert_ne!(ask_of(&mut f), Some(SpeechTarget::Person(other)), "believed empty: not asked");
        f.soc.minds.observe_state(cook, person_key(Stuff::Loaf, other), 2, now, now, Stability::Mutable);
        assert_eq!(ask_of(&mut f), Some(SpeechTarget::Person(other)), "believed to hold bread: asked");
    }
}

#[test]
fn mutter_is_voiced_once_per_need() {
    let mut f = Fix::new(&[Without::Food]);
    f.run(150);
    let said = cook_mutters(&f);
    let flour: Vec<_> = said.iter().filter(|m| m.0 == Some(Motive::Shortage(Stuff::Flour))).collect();
    assert_eq!(flour.len(), 1, "one mutter for the need, to nobody in particular: {said:?}");
    assert!(flour[0].1.to_lowercase().contains("wheat") || flour[0].1.to_lowercase().contains("flour"), "{}", flour[0].1);
    // Every need has at most one in the cooldown, and the same need is voiced again after it.
    let mut by_need: BTreeMap<String, usize> = BTreeMap::new();
    for m in &said {
        *by_need.entry(format!("{:?}", m.0)).or_default() += 1;
    }
    assert!(by_need.values().all(|&n| n == 1), "{by_need:?}");
    f.run(240);
    let times: Vec<GameTime> = f.life.chat().emissions().iter().filter(|e| e.speaker == f.cook && e.target == SpeechTarget::Open && e.motive == Some(Motive::Shortage(Stuff::Flour))).map(|e| e.at).collect();
    assert!(times.len() >= 2, "{:?}", cook_mutters(&f));
    assert!(times.windows(2).all(|w| w[1].since(w[0]) >= 3 * GameTime::HOUR), "a few hours between two mutters of one need: {times:?}");
    // A stocked shelf has nothing to mutter about.
    let mut full = Fix::new(&[]);
    full.run(150);
    assert!(!cook_mutters(&full).iter().any(|m| matches!(m.0, Some(Motive::Shortage(_)))), "{:?}", cook_mutters(&full));
}

#[test]
fn a_telling_out_of_earshot_does_not_teach_the_listener() {
    let mut f = Fix::new(&[]);
    let (cook, other) = (f.cook, f.other);
    f.soc.minds.adjust(cook, other, 40, 30, 0);
    f.run(1);
    let now = f.sim.now();
    perceive(cook, f.inn, f.sim.world(), f.life.living().unwrap(), &mut f.soc.minds, now, None);
    let candidate = candidates_beside(&mut f, cook, other).into_iter()
        .find(|c| c.kind == CandKind::Tell && c.target == SpeechTarget::Person(other)).unwrap();
    let key = candidate.claim().unwrap().key;
    // The two were together when the plan was made. At delivery they are far apart.
    let target = crate::speech::resident_stands(&f.sim)[other.index()];
    let far = Stand::outdoors(cook, world::Pos::new(if target.tile().x < 22 { 43 } else { 0 }, 0));
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    assert!(f.life.say_candidate(cook, &far, &candidate, &mut cx));
    let line = f.life.chat().recent().last().unwrap();
    assert!(line.deliveries.iter().any(|d| d.listener == other && d.reach == crate::speech::Reach::OutOfRange));
    assert!(!f.life.chat().motives().learn.iter().any(|l| {
        matches!(l, Learn::Told { who, teller, key: k, .. } if (*who, *teller, *k) == (other, cook, key))
    }));
}

#[test]
fn news_goes_to_who_does_not_know() {
    let mut f = Fix::new(&[]);
    let (cook, other) = (f.cook, f.other);
    f.soc.minds.adjust(cook, other, 40, 30, 0);
    f.run(1);
    let (now, inn) = (f.sim.now(), f.inn);
    perceive(cook, inn, f.sim.world(), f.life.living().expect("living"), &mut f.soc.minds, now, None);
    // The news of the shelf rests on a state seen; a deed of a neighbour may be told beside it.
    let news = |c: &[Candidate]| c.iter().filter(|c| c.kind == CandKind::Tell && c.evidence.is_some()).cloned().collect::<Vec<_>>();
    let first = news(&candidates_beside(&mut f, cook, other));
    assert_eq!(first.len(), 1, "something seen at the work is news to a liked neighbour");
    let c = &first[0];
    assert_eq!(c.target, SpeechTarget::Person(other));
    let claim = c.claim().expect("a claim");
    assert_eq!(claim.key.subject, inn.0 | PLACE_BIT, "it is about the inn it saw");
    assert!(matches!(admit::admit(c.plan.as_ref().expect("a plan"), c.claim(), &SpeakerView { minds: &f.soc.minds, who: cook, now }, &c.intent), Admission::Admitted(_)), "from its own observation");
    assert_ne!(c.plan.as_ref().expect("a plan").certainty, Certainty::Heard);
    // Once it is believed that the neighbour knows it, it is not news.
    f.soc.minds.note_saw_observe(cook, other, claim.key, now);
    let again = news(&candidates_beside(&mut f, cook, other));
    assert!(again.iter().all(|c| c.claim().map(|x| x.key) != Some(claim.key)), "{again:?}");
    // Nor to someone who is not liked.
    let mut cold = Fix::new(&[]);
    let (cook, other) = (cold.cook, cold.other);
    cold.soc.minds.adjust(cook, other, 40, -40, 0);
    cold.run(1);
    let (now, inn) = (cold.sim.now(), cold.inn);
    perceive(cook, inn, cold.sim.world(), cold.life.living().expect("living"), &mut cold.soc.minds, now, None);
    assert!(news(&candidates_beside(&mut cold, cook, other)).is_empty());
}

#[test]
fn hearsay_is_marked_heard() {
    let mut f = Fix::new(&[]);
    let (cook, other) = (f.cook, f.other);
    let teller = f.sim.world().people.iter().map(|p| p.id).find(|&p| p != cook && p != other).expect("a third");
    f.soc.minds.adjust(cook, other, 40, 30, 0);
    f.run(1);
    let now = f.sim.now();
    let shop = f.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).expect("a shop").id;
    let key = place_key(Stuff::Wood, shop);
    f.life.chat.motives_mut().learn.push(Learn::Told { who: cook, teller, key, value: Some(4), at: now });
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.learn_heard(&mut cx);
    }
    let says = |f: &mut Fix| candidates_beside(f, cook, other).into_iter().find(|c| c.kind == CandKind::Tell && c.claim().map(|x| x.key) == Some(key));
    let c = says(&mut f).expect("it passes on what it was told");
    let plan = c.plan.as_ref().expect("a plan");
    assert_eq!(plan.certainty, Certainty::Heard);
    assert_eq!(c.motive, Motive::Question);
    let view = SpeakerView { minds: &f.soc.minds, who: cook, now };
    assert!(matches!(admit::admit(plan, c.claim(), &view, &c.intent), Admission::Admitted(admit::Support::Told { teller: Some(t), .. }) if t == teller));
    // The one who told it is not told it back, and a teller found wanting is not passed on.
    assert_ne!(c.target, SpeechTarget::Person(teller));
    for _ in 0..8 {
        f.soc.minds.note_outcome(cook, teller, TrustDomain::StockReport, false, now);
    }
    assert!(says(&mut f).is_none(), "trust decides whether it is passed on");
}

#[test]
fn greeting_once_per_pair_per_day() {
    let (a, b, c) = (PersonId(1), PersonId(2), PersonId(3));
    let greet = |to: PersonId| Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
    let at = |h: u64| GameTime(0).plus(3 * GameTime::DAY + h * GameTime::HOUR);
    let mut m = Motives::default();
    assert!(m.may_greet(a, b, at(8)));
    m.said(a, &greet(b), 0, at(8));
    // Neither of the two greets the other again the same day, and others are not held back.
    assert!(!m.may_greet(a, b, at(9)) && !m.may_greet(b, a, at(11)));
    assert!(m.may_greet(a, c, at(9)) && m.may_greet(b, c, at(9)));
    // The afternoon is the same day.
    assert!(!m.may_greet(a, b, at(12)) && !m.may_greet(b, a, at(13)));
    assert!(m.may_greet(a, b, at(8 + 24)));
    m.said(b, &greet(a), 0, at(8 + 25));
    assert!(!m.may_greet(a, b, at(8 + 30)));
    assert_eq!(m.tally().by_class[Class::Greeting as usize], 2);
}

#[test]
fn a_fact_is_not_told_twice_to_one_listener_in_a_day_and_a_remark_not_twice_in_a_day() {
    let (a, b, c) = (PersonId(1), PersonId(2), PersonId(3));
    let key = StateKey { kind: 7, subject: 9 };
    let mut k = lingua::speech_plan::Content::new(Concept::Be);
    k.quality = Some(Quality::Fine);
    let tell = |to: PersonId, n: i32| Candidate { id: 1, kind: CandKind::Tell, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: Some(key), expected_cost: 0, urgency: 0, relevance: 0, plan: Some(have_plan(Concept::Flour, n as u32)), intent: Intent::Sincere, alt_of: None };
    let remark = |to: PersonId| Candidate { kind: CandKind::Remark, evidence: None, ..tell(to, 0) };
    let at = |d: u64, h: u64| GameTime(0).plus(d * GameTime::DAY + h * GameTime::HOUR);
    let mut m = Motives::default();
    assert_eq!(m.repeat_state(a, &tell(b, 4), at(3, 8)), (0, false));
    m.said(a, &tell(b, 4), 0, at(3, 8));
    // The same fact to the same listener is a repeat; to another it is not; a changed fact is new.
    assert_eq!(m.repeat_state(a, &tell(b, 4), at(3, 12)), (1, true));
    assert_eq!(m.repeat_state(a, &tell(c, 4), at(3, 12)), (0, false));
    assert!(!m.repeat_state(a, &tell(b, 3), at(3, 12)).1);
    // A day later it may be told again, with one said already counted.
    assert_eq!(m.repeat_state(a, &tell(b, 4), at(4, 8)), (1, false));
    // A remark is held for the day whoever hears it.
    m.said(a, &remark(b), 0, at(3, 9));
    assert!(m.repeat_state(a, &remark(c), at(3, 15)).1);
    assert!(!m.repeat_state(a, &remark(c), at(4, 9)).1);
    // The blocked line scores as cooling and the inhibit feature is whole.
    let st = ScoreState { blocked: true, repeats: 1, ..ScoreState::default() };
    assert!(score(&remark(c), &st) < Fx::ZERO);
    // The surfaces said lately are kept for a week and bounded.
    m.note_surface(a, "Well, hey.", at(3, 8));
    assert!(m.said_lately(a, "Well, hey.", at(9, 8)) && !m.said_lately(a, "Well, hey.", at(11, 8)) && !m.said_lately(b, "Well, hey.", at(3, 8)));
    for n in 0..100 {
        m.note_surface(a, &format!("line {n}"), at(3, 9));
    }
    assert!(m.surfaces[&a.0].len() <= 64);
}
