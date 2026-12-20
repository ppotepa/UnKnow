use super::*;
use world::{Who, Facet, Stuff, Site};

fn object(n: u32) -> RefKind {
    RefKind::Thing(n)
}

#[test]
fn it_resolves_and_two_objects_are_ambiguous() {
    let mut c = Context::new(1);
    c.next_turn(PersonId(1));
    c.mention(RefKind::Person(PersonId(2)));
    c.mention(object(7));
    assert_eq!(c.resolve(Some(false)), Resolve::One(object(7)));
    assert_eq!(c.resolve(Some(true)), Resolve::One(RefKind::Person(PersonId(2))));
    c.mention(object(8));
    assert_eq!(c.resolve(Some(false)), Resolve::Ambiguous(vec![object(8), object(7)]));
    for _ in 0..3 {
        c.next_turn(PersonId(2));
    }
    assert_eq!(c.resolve(Some(false)), Resolve::One(object(8)));
    assert_eq!(Context::new(2).resolve(None), Resolve::None);
}

#[test]
fn a_pending_question_is_answered_by_a_matching_claim() {
    let mut c = Context::new(1);
    let q = Claim::event("Attack").patient(Who::Person(PersonId(3))).asks(Facet::Agent);
    c.ask(Question { asker: PersonId(1), frame: q, turn: 0 });
    let other = Claim::event("Flee").agent(Who::Person(PersonId(9)));
    assert!(c.answer(&other).is_none());
    let wrong_patient = Claim::event("Attack").agent(Who::Person(PersonId(9))).patient(Who::Person(PersonId(4)));
    assert!(c.answer(&wrong_patient).is_none());
    let a = Claim::event("Attack").agent(Who::Person(PersonId(9))).patient(Who::Person(PersonId(3)));
    assert_eq!(c.answer(&a).map(|q| q.asker), Some(PersonId(1)));
    assert!(c.answer(&a).is_none());
}

fn blocked() -> Claim {
    Claim::event("Ruin").thing(Stuff::Work).at(Site::At(PlaceId(4)))
}

#[test]
fn a_corrected_belief_drops_only_what_rested_on_it() {
    let wolves = Claim::event("Frighten").agent(Who::SomeBeast).at(Site::Wild(2));
    let correction = blocked().not();
    let only = Reasons { frames: vec![blocked()] };
    assert_eq!(reconsider(&only, &correction), Reconsider::Drop);
    let two = Reasons { frames: vec![blocked(), wolves.clone()] };
    assert_eq!(reconsider(&two, &correction), Reconsider::KeepOther(1));
    assert_eq!(reconsider(&two, &wolves.fact()), Reconsider::Keep);
}

#[test]
fn digest_is_stable() {
    let build = || {
        let mut c = Context::new(3);
        c.next_turn(PersonId(1));
        c.mention(object(1));
        c.ask(Question { asker: PersonId(1), frame: Claim::event("Flee").asks_if(), turn: 1 });
        let mut h = Hash64::new();
        c.digest(&mut h);
        h.finish()
    };
    assert_eq!(build(), build());
}

#[test]
fn a_question_about_a_filled_role_hashes_as_its_message() {
    // Asks who the agent is, and also names the agent: the message cannot hold that
    // (13.1, loss 3), so the claim is not exact, and its bytes are the message's (4L1a).
    let q = Claim::event("Attack")
        .agent(Who::Person(PersonId(9)))
        .patient(Who::Person(PersonId(3)))
        .asks(Facet::Agent);
    assert_eq!(q.gist().agent, Who::Unknown, "the asked role holds no value");
    let mut c = Context::new(3);
    c.next_turn(PersonId(1));
    c.ask(Question { asker: PersonId(1), frame: q.clone(), turn: 1 });
    let mut got = Hash64::new();
    c.digest(&mut got);
    // The digest written from the claim: conv, turn, owner, topic, no referents, pending.
    let mut want = Hash64::new();
    want.u32(3).u32(1);
    want.u8(1).u32(1);
    want.u8(1);
    q.hash_into(&mut want);
    want.u8(1);
    want.u32(0);
    want.u32(1).u32(1).u32(1);
    q.hash_into(&mut want);
    assert_eq!(got.finish(), want.finish());
}

fn cn(name: &str) -> MclConcept {
    mcl::legend::concept(name).expect("known legend concept")
}

#[test]
fn scored_resolver_accepts_clear_winner_and_flags_close_rivals_ambiguous() {
    let mut c = Context::new(10);
    assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::None);

    c.next_turn(PersonId(1));
    let mara = RefKind::Person(PersonId(4));
    let tom = RefKind::Person(PersonId(5));

    // Agent mention: salience = 60 + 40 = 100 -> score = 520 + 300 + 60 = 880 >= 700.
    c.mention_weighted(mara, role_weight::AGENT_OR_TOPIC, false);
    assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::One(mara));

    // Patient mention on same turn: salience = 60 + 30 = 90 -> score = 520 + 270 + 60 = 850 (gap 30 < 140).
    c.mention_weighted(tom, role_weight::PATIENT_OR_THEME, false);
    assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::Ambiguous(vec![mara, tom]));

    // Re-mention Mara on next turn as agent: salience = 100 + 40 = 140 -> score = 1000 vs Tom 815 (gap 185 >= 140).
    c.next_turn(PersonId(2));
    c.mention_weighted(mara, role_weight::AGENT_OR_TOPIC, false);
    assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::One(mara));

    // After 9 turns without re-mention: Mara score = 1000 - 9 * 35 = 685 < 700 -> None (though still in referents).
    for _ in 0..9 {
        c.next_turn(PersonId(1));
    }
    assert!(!c.referents().is_empty());
    assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::None);
}

#[test]
fn specific_thing_filter_excludes_generic_kind_while_thing_or_kind_accepts_it() {
    let mut c = Context::new(11);
    let bread = cn("Bread");
    let have_bread = Message::parse(
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread",
    )
    .unwrap();

    c.next_turn(PersonId(1));
    c.ingest_message(&have_bread, PersonId(1));
    assert_eq!(c.focus_concepts(), vec![bread]);
    // First/second-person conversation partners do not pollute third-person pronoun resolution.
    assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::None);

    // Next turn: "How much is it?" resolves generic bread via ThingOrKind, while SpecificThing rejects generic Kind.
    c.next_turn(PersonId(1));
    assert_eq!(c.resolve_scored(RefFilter::ThingOrKind), Resolve::One(RefKind::Kind(bread)));
    assert_eq!(c.resolve_scored(RefFilter::SpecificThing), Resolve::None);

    // Introducing a specific world object satisfies SpecificThing.
    c.mention_weighted(RefKind::Thing(42), role_weight::PATIENT_OR_THEME, false);
    assert_eq!(c.resolve_scored(RefFilter::SpecificThing), Resolve::One(RefKind::Thing(42)));
}

#[test]
fn qud_completes_followup_fragment_and_short_answer() {
    let mut c = Context::new(12);
    let q_cost = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Bread | n2 En asked",
    )
    .unwrap();
    c.next_turn(PersonId(1));
    c.ingest_message(&q_cost, PersonId(1));

    // Follow-up fragment: "And the fish?" -> "How much does fish cost?"
    let fish_frag = Ent::Desc {
        concept: cn("Fish"),
        count: None,
        qualities: Vec::new(),
        of: None,
        given: false,
    };
    let followup = c.complete_fragment(&fish_frag, true).expect("completed follow-up question");
    assert_eq!(followup.validate(), Ok(()));
    assert_eq!(
        followup.spell(),
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Fish | n2 En asked",
    );

    // Short answer fragment: "When will you come?" -> "Tomorrow."
    let q_when = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 t:fut | n1 En addressee | n2 En L1 | n3 En asked",
    )
    .unwrap();
    c.next_turn(PersonId(1));
    c.ingest_message(&q_when, PersonId(1));
    let tomorrow_frag = Ent::Desc {
        concept: cn("Tomorrow"),
        count: None,
        qualities: Vec::new(),
        of: None,
        given: false,
    };
    let short_answer = c.complete_fragment(&tomorrow_frag, false).expect("completed short answer");
    assert_eq!(short_answer.validate(), Ok(()));
    assert_eq!(
        short_answer.spell(),
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 t:fut | n1 En addressee | n2 En L1 | n3 En D Tomorrow",
    );

    // Claim-backed QUD lifecycle: AskWh pushes top_question, short answer closes it, topic still licenses follow-up.
    let q_who = Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Attack agent:n1 patient:n2 | n1 En asked | n2 En P3",
    )
    .unwrap();
    c.next_turn(PersonId(1));
    c.ingest_message(&q_who, PersonId(1));
    assert!(c.top_question().is_some());
    let ans_who = c.complete_fragment(&Ent::Person(9), false).expect("completed person answer");
    assert_eq!(
        ans_who.spell(),
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Attack agent:n1 patient:n2 | n1 En P9 | n2 En P3",
    );
    c.next_turn(PersonId(2));
    c.ingest_message(&ans_who, PersonId(2));
    assert!(c.top_question().is_none());
    let after_ans = c.complete_fragment(&Ent::Person(4), true).expect("follow-up via topic");
    assert_eq!(
        after_ans.spell(),
        "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Attack agent:n1 patient:n2 | n1 En asked | n2 En P4",
    );
}

#[test]
fn givenness_distinguishes_in_focus_familiar_and_new() {
    let mut c = Context::new(13);
    let bread = RefKind::Kind(cn("Bread"));
    let fish = RefKind::Kind(cn("Fish"));
    let loaf = RefKind::Thing(77);

    assert_eq!(c.givenness(bread), Givenness::New);
    assert_eq!(c.givenness(loaf), Givenness::New);

    // Mentioned in current turn with no rivals -> InFocus ("it").
    c.next_turn(PersonId(1));
    c.mention_weighted(bread, role_weight::PATIENT_OR_THEME, true);
    assert_eq!(c.givenness(bread), Givenness::InFocus);

    // Next turn (previous turn, distance 1) and still clear winner -> InFocus ("it").
    c.next_turn(PersonId(2));
    assert_eq!(c.givenness(bread), Givenness::InFocus);

    // Rival mentioned within AMBIGUITY_MARGIN -> demotes both to Familiar ("the bread", "the fish").
    c.mention_weighted(fish, role_weight::PATIENT_OR_THEME, true);
    assert_eq!(c.givenness(bread), Givenness::Familiar);
    assert_eq!(c.givenness(fish), Givenness::Familiar);
    assert_eq!(c.focus_concepts(), vec![cn("Fish"), cn("Bread")]);

    // Clear winner mentioned 2 turns ago (distance > 1) -> Familiar, not InFocus.
    c.mention_weighted(loaf, role_weight::AGENT_OR_TOPIC, true);
    c.mention_weighted(loaf, role_weight::AGENT_OR_TOPIC, false);
    assert_eq!(c.givenness(loaf), Givenness::InFocus);
    c.next_turn(PersonId(1));
    c.next_turn(PersonId(2));
    assert_eq!(c.givenness(loaf), Givenness::Familiar);
}
