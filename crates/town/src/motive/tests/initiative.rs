use super::*;
use crate::motive::initiative::{Fact, Skip, Status, KEEP};
use crate::speech::Reach;

fn hashes(f: &Fix) -> (u64, u64, u64) {
    (f.sim.hash(), f.soc.hash(), f.life.hash())
}

#[test]
fn initiative_trace_opportunities() {
    for shortage in [true, false] {
        let without: &[Without] = if shortage { &[Without::Food] } else { &[] };
        let (mut original, mut watched) = (Fix::new(without), Fix::new(without));
        assert!(original.life.initiative_observations().is_none());
        watched.life.watch_initiative(true);
        original.run(1);
        watched.run(1);
        let at_decision = hashes(&original);
        assert_eq!(hashes(&watched), at_decision);
        let t = watched.life.initiative_observations().unwrap().clone();
        assert_eq!(watched.life.initiative_observations(), Some(&t));
        let cook = watched.cook;
        let l = t.looks.iter().find(|l| l.who == cook).unwrap();
        assert_eq!((l.skip, l.omitted), (None, 0));
        assert_eq!(l.sources.iter().map(|s| s.count).sum::<usize>(), l.ranked.len());
        assert!(l.people.is_some());
        assert_eq!(l.nominated(CandKind::Wait), Some(true));
        let mutters = l.ranked.iter().find(|a| a.pick.kind == CandKind::Mutter && a.pick.motive == Motive::Shortage(Stuff::Flour));
        assert_eq!(mutters.is_some(), shortage, "no flour shortage in the stocked control");
        if let Some(alternative) = mutters {
            let d = l.decision.unwrap();
            assert_eq!(d.winner.kind, CandKind::ExpressNeed);
            assert_eq!(alternative.source, Some("murmur"));
            assert_ne!(alternative.status, Status::Chosen);
            assert!(alternative.pick.acting < d.winner.acting);
            assert_eq!(l.nominated(CandKind::Mutter), Some(true));
            let line = t.lines.iter().find(|e| Some(e.speech) == l.speech).unwrap();
            assert_eq!((line.who, line.target), (cook, d.winner.target));
            assert!(line.audible > 0);
            let mut clipped = l.clone();
            clipped.omitted = clipped.ranked.len();
            clipped.ranked.clear();
            assert_eq!(clipped.nominated(CandKind::Tell), None);
            assert_eq!(clipped.nominated(CandKind::ExpressNeed), Some(true));
        }
        assert!(t.looks.iter().any(|r| r.decision.is_some_and(|d| d.fate == Fate::Silence) && r.speech.is_none()));
        assert_eq!(watched.life.take_initiative(), Some(t));
        assert!(watched.life.initiative_observations().unwrap().looks.is_empty());
        assert_eq!(hashes(&watched), at_decision);
        original.run(1);
        watched.run(1);
        assert_eq!(hashes(&original), hashes(&watched));
        assert_eq!(original.cook_lines(), watched.cook_lines());
    }
}

#[test]
fn initiative_trace_opportunities_out_of_range_is_an_emission() {
    let mut f = Fix::new(&[]);
    let (cook, other) = (f.cook, f.other);
    f.soc.minds.adjust(cook, other, 40, 30, 0);
    f.run(1);
    let now = f.sim.now();
    perceive(cook, f.inn, f.sim.world(), f.life.living().unwrap(), &mut f.soc.minds, now, None);
    let c = candidates_beside(&mut f, cook, other).into_iter()
        .find(|c| c.kind == CandKind::Tell && c.target == SpeechTarget::Person(other)).unwrap();
    let target = crate::speech::resident_stands(&f.sim)[other.index()];
    let far = Stand::outdoors(cook, world::Pos::new(if target.tile().x < 22 { 43 } else { 0 }, 0));
    f.life.watch_initiative(true);
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    assert!(f.life.say_candidate(cook, &far, &c, &mut cx));
    let t = f.life.take_initiative().unwrap();
    let line = t.lines[0];
    assert_eq!((line.target_reach, line.target_understood), (Some(Reach::OutOfRange), Some(false)));
    let actual = f.life.chat().recent().last().unwrap();
    assert_eq!(line.speech, actual.id);
    assert_eq!(line.audible, actual.deliveries.iter().filter(|d| d.reach != Reach::OutOfRange).count());
    assert_eq!(line.fact, c.claim().map(Fact::State));
    let mut paraphrase = line;
    paraphrase.wording ^= 1;
    assert_eq!(line.same_fact(&paraphrase), Some(true));
    let mut different = line;
    if let Some(Fact::State(ref mut fact)) = different.fact {
        fact.value = Some(fact.value.unwrap_or(0).wrapping_add(1));
    }
    assert_eq!(line.same_fact(&different), Some(false));
    assert_eq!(line.wording, different.wording);
    different.fact = None;
    assert_eq!(line.same_fact(&different), None);
}

#[test]
fn initiative_trace_opportunities_bounds_and_skips() {
    let mut f = Fix::new(&[]);
    f.life.watch_initiative(true);
    let m = f.life.chat.motives_mut();
    for i in 0..=KEEP {
        m.look(f.cook, GameTime(i as u64), Some(Skip::Pending));
    }
    let t = f.life.initiative_observations().unwrap();
    assert_eq!((t.looks.len(), t.dropped_looks, t.looks[0].at), (KEEP, 1, GameTime(1)));
    assert_eq!(t.looks[0].nominated(CandKind::Tell), None);
    f.life.watch_initiative(false);
    assert!(f.life.take_initiative().is_none());
}
