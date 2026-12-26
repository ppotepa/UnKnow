use super::*;
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Content, Frame, Reading, Utterance};
use std::cell::RefCell;

fn ground(t: &Town) -> Ground<'_> {
    Ground {
        sim: &t.sim,
        soc: &t.soc,
        needs: None,
        living: None,
        projects: &t.projects,
        stands: t.stands.clone(),
        quote: None,
        requests: &[],
    }
}

fn route(t: &Town, me: PersonId, question: &Message, wh: Wh) -> (String, Option<Basis>) {
    let g = ground(t);
    // Keep the MCL gap identical. Only the act in the reading changes.
    let mut c = Content::new(Concept::See);
    c.agent = Arg::Addressee;
    c.thing = Arg::Asked;
    c.frame = Some(Frame {
        tense: Some(Tense::Past),
        aspect: None,
        modality: Modality::None,
        act: None,
        message: Some(Box::new(question.clone())),
    });
    let reading = Reading {
        utt: Utterance {
            act: Act::AskWh(wh),
            content: Some(c),
            cue: None,
        },
        confidence: 92,
        certainty: lingua::marks::Certainty::Sure,
    };
    let heard = Analysis {
        readings: vec![reading],
        ..Default::default()
    };
    let cell = RefCell::new(crate::trace::Trace::default());
    let tr = Trade {
        organic: true,
        intent: true,
        basis: true,
        trace: Some(&cell),
        ..Trade::OLD
    };
    assert!(tr.expected_wh.is_none());
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(asker(t));
    let turn = crate::reply::respond(me, &heard, &mut ctx, &g, t.sim.now(), 0, &tr);
    let basis = turn.map(|turn| {
        assert!(turn.deed().is_none());
        turn.parts[turn.main].basis
    });
    (cell.into_inner().arm(), basis)
}

#[test]
fn expected_kind_routes_from_answer_one() {
    let mut t = town();
    let me = p(1);
    let claim = |value: &str| {
        let wire = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En P{} | n2 En {value}", me.0);
        Claim::try_from_message_wide(&Message::parse(&wire).unwrap()).expect("a held sight")
    };
    let question = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En asked").unwrap();
    hold(&mut t, me, claim("L1"), 100);
    assert!(!matches!(
        route(&t, me, &question, Wh::Who).1,
        Some(Basis::Held(_))
    ));
    hold(&mut t, me, claim("P3"), 65);

    let untyped = answers(&t, me, &question);
    assert_eq!(untyped.len(), 2);
    let basis_of = |ent| {
        let node = Node::En(ent);
        untyped
            .iter()
            .find(|f| f.message.nodes.contains(&node))
            .unwrap()
            .basis
    };
    let place = basis_of(Ent::Place(1));
    let person = basis_of(Ent::Person(3));
    assert_ne!(place, person);
    assert_eq!(untyped[0].basis, place);
    assert_eq!(
        route(&t, me, &question, Wh::Who),
        ("query".into(), Some(person))
    );
    assert_eq!(
        route(&t, me, &question, Wh::Where),
        ("query".into(), Some(place))
    );

    // Whose has no typed filter. Compare the legacy candidate order directly.
    let g = ground(&t);
    let tr = Trade {
        basis: true,
        expected_wh: Some(Wh::Whose),
        ..Trade::OLD
    };
    let q = Query {
        me,
        asker: asker(&t),
        now: t.sim.now(),
        g: &g,
        tr: &tr,
    };
    let whose = ask(&q, &question);
    assert!(whose
        .iter()
        .map(|f| f.basis)
        .eq(untyped.iter().map(|f| f.basis)));
}
