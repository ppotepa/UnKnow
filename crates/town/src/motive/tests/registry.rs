//! The candidate registry (A07): the ordered sources give exactly the list the one long function gave.
//!
//! The old direct path is kept here, only here, as it stood before the registry. Two towns built the
//! same way stand for one frozen input: the old path runs on one, the registry on the other, so no
//! effect is applied twice to the same state.

use super::candidates::{append, customer_candidate, SOURCES};
use super::*;

#[path = "extension.rs"]
mod extension;

/// The candidate list as one function built it before the registry: the same steps, in one body.
#[allow(clippy::too_many_arguments)]
fn direct(life: &mut Life, who: PersonId, me: &Stand, stands: &[Stand], grid: &Grid, variants: bool, working: bool, cx: &mut Ctx) -> Vec<Candidate> {
    let now = cx.sim.now();
    let mut out = vec![Candidate { id: 0, kind: CandKind::Wait, target: SpeechTarget::SelfTalk, motive: Motive::Question, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None }];
    if cx.sim.bodies()[who.index()].activity == Activity::Work {
        let keep = Candidate { kind: CandKind::KeepWorking, ..out[0].clone() };
        append(&mut out, keep);
    }
    let sight = Sight::in_town(cx.sim, stands);
    let mut near: Vec<(i32, PersonId)> = grid
        .column(me)
        .map(|i| &stands[i])
        .filter(|s| s.who != who && within(&sight, me, s))
        .filter(|s| s.who.index() >= life.folk || !asleep(cx.sim, s.who))
        .map(|s| (gap(me, s), s.who))
        .collect();
    near.sort();
    let world = cx.sim.world();
    let living = life.living.as_ref();
    let work = world.person(who).work;
    if let Some(l) = living {
        let cook = world.place(work).kind == PlaceKind::Tavern && {
            let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
            cook_of(world, &jobs, work) == Some(who)
        };
        if cook {
            if let Some(&(_, first)) = near.first() {
                for (kind, lacking, key) in shortages(who, work, l, &cx.soc.minds, now) {
                    let Some(word) = concept_of(kind) else { continue };
                    let open = |o: PersonId| !life.chat.motives().blocked(who, o, kind, lacking, now);
                    let pick = near.iter().find(|&&(_, o)| open(o) && knows_and_trusted(&cx.soc.minds, who, o, kind)).or_else(|| near.iter().find(|&&(_, o)| open(o)));
                    let Some(&(_, to)) = pick else {
                        life.chat.motives_mut().note_unmet(who, first, kind, now);
                        continue;
                    };
                    let stale = cx.soc.minds.evidence_age(who, key, now).is_some_and(|a| a.since_held > GameTime::DAY);
                    let c = Candidate { id: 0, kind: CandKind::ExpressNeed, target: SpeechTarget::Person(to), motive: Motive::Shortage(kind), evidence: Some(key), expected_cost: 5, urgency: if stale { 40 } else { 70 }, relevance: 80, plan: Some(need_plan(word, lacking)), intent: Intent::Sincere, alt_of: None };
                    append(&mut out, c);
                }
            }
        }
        let hungry = l.hunger(who) >= HUNGRY;
        let loaves = |o: PersonId| believed(&cx.soc.minds, who, person_key(Stuff::Loaf, o), now);
        let open = |o: PersonId| !life.chat.motives().asked(who, o, Stuff::Loaf).is_some_and(|a| a.at.day() == now.day()) && loaves(o) != Some(0);
        let holder = near.iter().find(|&&(_, o)| open(o) && loaves(o).is_some_and(|n| n > 0)).or_else(|| near.iter().find(|&&(_, o)| open(o)));
        if hungry && holder.is_none() {
            if let Some(&(_, first)) = near.first() {
                life.chat.motives_mut().note_unmet(who, first, Stuff::Loaf, now);
            }
        }
        if let (Some(&(_, to)), true) = (holder, hungry) {
            let c = Candidate { id: 0, kind: CandKind::ExpressNeed, target: SpeechTarget::Person(to), motive: Motive::Hunger, evidence: None, expected_cost: 5, urgency: l.hunger(who), relevance: 80, plan: Some(need_plan(Concept::Bread, 1)), intent: Intent::Sincere, alt_of: None };
            append(&mut out, c);
        }
    }
    if let Some(c) = life.inn_view(who, me, &near, cx).as_ref().and_then(customer_candidate) {
        append(&mut out, c);
    }
    life.volunteer_candidates(who, cx, &mut |c| append(&mut out, c));
    let best = near
        .iter()
        .filter(|&&(_, o)| o.index() < life.folk && life.chat.motives().may_greet(who, o, now))
        .filter(|&&(_, o)| {
            let habit = life.chat.motives().greeted_yesterday(who, o, now);
            let (a, b) = (who.0.min(o.0), who.0.max(o.0));
            !habit || draw_below(life.seed, stream::TALK, u64::from(a), SALT ^ 0x4752 ^ u64::from(b) << 8, u64::from(now.day() as u32), 2) == 0
        })
        .map(|&(gap, o)| (cx.soc.minds.relation(who, o), gap, o))
        .filter(|(r, _, _)| r.familiarity >= 20 && r.liking >= 0)
        .max_by_key(|(r, gap, o)| (r.familiarity, std::cmp::Reverse(*gap), std::cmp::Reverse(o.0)));
    if let Some((r, _, o)) = best {
        let c = Candidate { id: 0, kind: CandKind::Greet, target: SpeechTarget::Person(o), motive: Motive::Greeting, evidence: None, expected_cost: 12, urgency: 30, relevance: 40 + r.familiarity / 2, plan: Some(Say::bare(Act::Greet).plan()), intent: Intent::Sincere, alt_of: None };
        append(&mut out, c);
    }
    let mut murmurs = Vec::new();
    life.murmur_candidates(who, me, &near, working, cx, &mut |c| murmurs.push(c));
    for c in murmurs {
        if !life.chat.motives().small.held_back(who, &c, now) {
            append(&mut out, c);
        }
    }
    life.player_candidates(who, &near, working, cx, &mut |c| append(&mut out, c));
    life.src_people(&super::super::candidates::Gather { who, me: *me, near: near.clone(), working, variants }, cx, &mut out);
    if variants {
        let first = near.first().map(|&(_, o)| o);
        let bases: Vec<Candidate> = out.iter().filter(|c| c.kind == CandKind::ExpressNeed && c.target == SpeechTarget::Person(first.unwrap_or(who))).cloned().collect();
        for b in bases {
            for &(_, o) in near.iter().skip(1).take(VARIANTS) {
                append(&mut out, Candidate { target: SpeechTarget::Person(o), alt_of: Some(b.id), ..b.clone() });
            }
        }
    }
    out
}

/// What `resident_turn` decides from a list: the rule scores, the tie draws, the order and the winner.
pub(super) fn ranked(f: &Fix, who: PersonId, cands: &[Candidate]) -> (Vec<Fx>, Vec<u64>, Vec<usize>, usize) {
    let (seed, now) = (f.sim.world().params.seed, f.sim.now());
    let state = ScoreState { silent_for: RATE, working: true, ..ScoreState::default() };
    let scores: Vec<Fx> = cands.iter().map(|c| score(c, &state)).collect();
    let ties: Vec<u64> = cands.iter().map(|c| draw(seed, stream::TALK, who.0 as u64, SALT ^ u64::from(c.alt_of.unwrap_or(c.id)), now.0)).collect();
    let order = scores_order(cands, &scores, &ties);
    let win = chosen(cands, &order, &scores);
    (scores, ties, order, win)
}

/// One frozen input: the cook with a stranger and an acquaintance near, after `minutes` of town life.
pub(super) fn frozen(minutes: u32) -> Fix {
    let mut f = two_listeners(None);
    f.run(minutes);
    f
}

/// Runs one path on its own copy of the input: the candidates, the ranking, and what the sources left behind.
fn run_path(minutes: u32, variants: bool, registry: bool) -> (Vec<Candidate>, (Vec<Fx>, Vec<u64>, Vec<usize>, usize), usize) {
    let mut f = frozen(minutes);
    let who = f.cook;
    let stands = f.life.chat_stands(&f.sim);
    let me = stands[who.index()];
    let grid = Grid::build(&stands);
    let cands = {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        if registry {
            f.life.candidates(who, &me, &stands, &grid, variants, true, &mut cx)
        } else {
            direct(&mut f.life, who, &me, &stands, &grid, variants, true, &mut cx)
        }
    };
    let rank = ranked(&f, who, &cands);
    let unmet = f.life.chat().motives().outcomes().iter().count();
    (cands, rank, unmet)
}

fn check_the_registry_gives_the_direct_path(at: &[u32], variants: &[bool]) {
    let mut longest = 0;
    for &minutes in at {
        for &variants in variants {
            let old = run_path(minutes, variants, false);
            let new = run_path(minutes, variants, true);
            assert_eq!(old.0, new.0, "candidates after {minutes} minutes, variants {variants}");
            assert_eq!(old.1, new.1, "scores, tie draws, order and winner after {minutes} minutes, variants {variants}");
            assert_eq!(old.2, new.2, "recorded unmet needs after {minutes} minutes, variants {variants}");
            longest = longest.max(new.0.len());
        }
    }
    assert!(longest > 1, "some scenario had more than silence to compare");
}

#[test]
fn the_registry_gives_the_candidates_ranks_and_winner_of_the_direct_path_short() {
    check_the_registry_gives_the_direct_path(&[45], &[true]);
}

mod slow {
    use super::*;

    #[test]
    fn the_registry_gives_the_candidates_ranks_and_winner_of_the_direct_path() {
        check_the_registry_gives_the_direct_path(&[0, 45, 300], &[false, true]);
    }
}

#[test]
fn the_sources_run_in_one_fixed_order_and_silence_stays_first() {
    let names: Vec<&str> = SOURCES.iter().map(|s| s.0).collect();
    assert_eq!(names, ["keep_working", "needs", "customer", "volunteer", "greeting", "murmur", "player", "news", "people", "variants"]);
    let (cands, ..) = run_path(0, true, true);
    assert_eq!(cands[0].kind, CandKind::Wait);
    assert!(cands.iter().enumerate().all(|(i, c)| usize::from(c.id) == i), "an id is the place in the list");
}
