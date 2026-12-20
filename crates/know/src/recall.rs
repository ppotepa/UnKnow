//! Spreading-activation memory recall over MCL concepts (`docs/lingua.md` 16.6).

use std::collections::BTreeMap;

use crate::claim::Claim;
use crate::held::Held;
use crate::Minds;
use kernel::{GameTime, PersonId, Unit};
use lingua::mcl::{self, dict, Act, Ent, Message, Node};
use world::Evidence;

/// Epistemic status of a recalled belief in one person's mind (adapted from lexFlex ClaimStatus).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EpistemicStatus {
    /// Firsthand or multi-witness / high-confidence (>= 75%) and uncontested.
    Supported,
    /// Hearsay / told (`hops >= 1` or `teller.is_some()`) and uncontested, below 75% or non-witnessed.
    AttributedOnly,
    /// Another belief held by the same person contradicts this claim.
    Contested,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Recalled {
    pub held: Held,
    pub score: i32,
    pub hop_distance: u8,
    pub status: EpistemicStatus,
}

/// All MCL legend concepts named in `m` (from `Node::Ev.concept` and `Ent::Desc { concept, qualities, .. }`), sorted and deduplicated.
pub fn message_concepts(m: &Message) -> Vec<mcl::Concept> {
    let mut out = Vec::new();
    for n in &m.nodes {
        match n {
            Node::Ev { concept, .. } => {
                if mcl::legend::get(*concept).is_some() {
                    out.push(*concept);
                }
            }
            Node::En(Ent::Desc { concept, qualities, .. }) => {
                if mcl::legend::get(*concept).is_some() {
                    out.push(*concept);
                }
                for q in qualities {
                    if mcl::legend::get(*q).is_some() {
                        out.push(*q);
                    }
                }
            }
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}

fn message_asserts(m: &Message) -> bool {
    matches!(
        m.act,
        Act::Assert | Act::Report | Act::Confirm | Act::Deny | Act::Promise | Act::Offer | Act::Announce
    )
}

fn claims_clash(a: &Claim, b: &Claim) -> bool {
    a != b && (crate::contradicts_claims(a, b) || a.message().contradicts(b.message()))
}

fn classify_status(held: &Held, contested: bool) -> EpistemicStatus {
    if contested {
        return EpistemicStatus::Contested;
    }
    let high_conf = held.confidence >= Unit::from_percent(75);
    let supported = held.evidence >= Evidence::Witnessed
        || (held.evidence == Evidence::Told && high_conf)
        || (held.hops == 0 && held.teller.is_none() && high_conf);
    if supported {
        EpistemicStatus::Supported
    } else {
        EpistemicStatus::AttributedOnly
    }
}

impl Minds {
    /// Spreading-activation recall over `who`'s `held_of(who)` using `lingua::mcl::dict::neighbors`.
    /// - `cues`: query concepts (hop 0 weight = +240, hop 1 via `dict::neighbors` = +120, hop 2 = +60).
    /// - `focus`: active conversation concepts (+70 per shared concept).
    /// - Only returns asserting claims (`held.claim.message()` asserts/promises/offers, not questions) that match at least one cue within `max_hops` (0..=2).
    /// - Integer score adds:
    ///   - concept activation sum (direct +240, 1-hop +120, 2-hop +60)
    ///   - focus overlap (+70 each)
    ///   - confidence percent (`(u32::from(held.confidence.0) * 100 / 65535) as i32 * 3`)
    ///   - recency bonus (`100i32.saturating_sub(now.day().saturating_sub(held.acquired.day()) as i32 * 5).max(0)`)
    ///   - penalty `-80` if `EpistemicStatus::Contested`
    /// - Sorted by `b.score.cmp(&a.score).then_with(|| a.held.claim.cmp(&b.held.claim))`.
    pub fn held_about(
        &self,
        who: PersonId,
        cues: &[mcl::Concept],
        focus: &[mcl::Concept],
        max_hops: u8,
        now: GameTime,
    ) -> Vec<Recalled> {
        if cues.is_empty() {
            return Vec::new();
        }
        let all = self.held_of(who);
        if all.is_empty() {
            return Vec::new();
        }
        let cap = max_hops.min(2);
        let mut cue_set: Vec<mcl::Concept> = cues.to_vec();
        cue_set.sort();
        cue_set.dedup();

        let mut focus_set: Vec<mcl::Concept> = focus.to_vec();
        focus_set.sort();
        focus_set.dedup();

        // Map reachable concept -> (accumulated activation weight, shortest hop distance).
        let mut activation: BTreeMap<mcl::Concept, (i32, u8)> = BTreeMap::new();
        for &cue in &cue_set {
            let entry = activation.entry(cue).or_insert((0, u8::MAX));
            entry.0 += 240;
            entry.1 = 0;
            if cap >= 1 {
                for (nb, hop, _rel) in dict::neighbors(cue, cap) {
                    let w = match hop {
                        1 => 120,
                        2 => 60,
                        _ => 0,
                    };
                    if w > 0 {
                        let e = activation.entry(nb).or_insert((0, u8::MAX));
                        e.0 += w;
                        if hop < e.1 {
                            e.1 = hop;
                        }
                    }
                }
            }
        }

        let mut out = Vec::new();
        for held in all {
            if !message_asserts(held.claim.message()) {
                continue;
            }
            let concepts = message_concepts(held.claim.message());
            let mut act_sum = 0i32;
            let mut min_hop: Option<u8> = None;
            for c in &concepts {
                if let Some(&(w, hop)) = activation.get(c) {
                    act_sum += w;
                    min_hop = Some(min_hop.map_or(hop, |cur| cur.min(hop)));
                }
            }
            let Some(hop_distance) = min_hop else {
                continue;
            };
            let focus_hits = concepts
                .iter()
                .filter(|c| focus_set.binary_search(c).is_ok())
                .count() as i32;
            let conf_pct = (u32::from(held.confidence.0) * 100 / 65535) as i32;
            let age_days = now.day().saturating_sub(held.acquired.day()).min(1_000) as i32;
            let recency = 100i32.saturating_sub(age_days * 5).max(0);
            let contested = all.iter().any(|other| claims_clash(&other.claim, &held.claim));
            let status = classify_status(held, contested);
            let penalty = if status == EpistemicStatus::Contested { 80 } else { 0 };
            let score = act_sum + focus_hits * 70 + conf_pct * 3 + recency - penalty;
            out.push(Recalled {
                held: held.clone(),
                score,
                hop_distance,
                status,
            });
        }
        out.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.held.claim.cmp(&b.held.claim)));
        out
    }

    /// Finds any belief held by `who` that contradicts `incoming` (via `Claim::contradicts` or `Message::contradicts`), returning the strongest one.
    pub fn contradicting_held(&self, who: PersonId, incoming: &Claim) -> Option<&Held> {
        self.held_of(who)
            .iter()
            .filter(|h| claims_clash(&h.claim, incoming))
            .max_by_key(|h| (h.evidence, h.confidence, h.acquired))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::build::{deed, feels, incident, owes};
    use kernel::{Hash64, PlaceId};
    use lingua::mcl::gist::{is_narrow_verb, Gist, Site, Stance, Stuff, Who};
    use lingua::mcl::rungs::Facet;
    use world::{social, Feeling};

    fn p(n: u32) -> PersonId {
        PersonId(n)
    }

    fn cn(name: &str) -> mcl::Concept {
        mcl::legend::concept(name).expect("known legend concept")
    }

    fn parse_wide(mcl_text: &str) -> Claim {
        let msg = Message::parse(mcl_text).expect("valid MCL text");
        Claim::try_from_message_wide(&msg).expect("wide claim accepted")
    }

    #[test]
    fn narrow_claims_keep_exact_bytes_and_order_key() {
        for v in Gist::VERBS {
            assert!(is_narrow_verb(v), "{v} should be narrow");
        }
        assert!(!is_narrow_verb("Sell"));
        assert!(!is_narrow_verb("Be"));
        assert!(!is_narrow_verb("Come"));
        assert!(!is_narrow_verb("Like"));

        let narrow_samples = vec![
            deed("Attack", p(1), Who::Person(p(2)), Stuff::None, PlaceId(3), 7),
            deed("Steal", p(2), Who::Person(p(1)), Stuff::Coins(12), PlaceId(4), 9),
            deed("Give", p(3), Who::Kind(2), Stuff::Item(0), PlaceId(1), 5),
            deed("Kill", p(4), Who::Beast(0), Stuff::None, PlaceId(2), 11),
            deed("Attack", p(1), Who::Person(p(2)), Stuff::None, PlaceId(3), 7).not(),
            deed("Attack", p(1), Who::Person(p(2)), Stuff::None, PlaceId(3), 7).maybe(),
            deed("Need", p(1), Who::Unknown, Stuff::Help, PlaceId(2), 3).wanted_by(Who::Person(p(2))),
            deed("Steal", p(2), Who::Person(p(1)), Stuff::Coins(12), PlaceId(4), 9).asks(Facet::Agent),
            deed("Steal", p(2), Who::Person(p(1)), Stuff::Coins(12), PlaceId(4), 9).asks_if(),
            feels(p(1), Feeling::Trust, p(2)),
            owes(p(2), p(3), 15),
            incident(social::incident::BOAR, PlaceId(2), 4),
        ];

        let mut wide_built = Vec::new();
        for narrow in &narrow_samples {
            let msg = narrow.message();
            let via_narrow = Claim::try_from_message(msg).unwrap();
            let via_wide = Claim::try_from_message_wide(msg).unwrap();
            assert!(!via_narrow.is_wide());
            assert!(!via_wide.is_wide());
            assert_eq!(via_wide, via_narrow);
            assert_eq!(via_wide.cmp(&via_narrow), std::cmp::Ordering::Equal);
            assert_eq!(via_wide.encode(), via_narrow.encode());
            assert_eq!(Claim::decode_wide(&via_wide.encode()), Some(via_narrow.clone()));
            let mut h1 = Hash64::new();
            let mut h2 = Hash64::new();
            via_narrow.hash_into(&mut h1);
            via_wide.hash_into(&mut h2);
            assert_eq!(h1.finish(), h2.finish());
            assert_eq!(Gist::of_wide(msg), Gist::of(msg));
            wide_built.push(via_wide);
        }

        // Verify pairwise Ord across all narrow claims is 100% identical.
        for (i, a) in narrow_samples.iter().enumerate() {
            for (j, b) in narrow_samples.iter().enumerate() {
                assert_eq!(a.cmp(b), wide_built[i].cmp(&wide_built[j]));
            }
        }
    }

    #[test]
    fn wide_claims_accept_sell_be_come_like_promise_and_detect_contradiction() {
        let sell_pos = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 place:n3 | n1 En D Baker | n2 En D Bread | n3 En L2",
        );
        let sell_neg = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 place:n3 neg | n1 En D Baker | n2 En D Bread | n3 En L2",
        );
        assert!(sell_pos.is_wide() && sell_neg.is_wide());
        assert!(Claim::try_from_message(sell_pos.message()).is_err());
        assert_eq!(sell_pos.gist().verb, "Sell");
        assert_eq!(sell_pos.gist().place, Site::At(PlaceId(2)));
        assert_eq!(sell_pos.gist().mode, Stance::Fact);
        assert_eq!(sell_neg.gist().mode, Stance::Not);
        assert!(sell_pos.contradicts(&sell_neg));
        assert!(sell_neg.contradicts(&sell_pos));
        assert_eq!(Claim::decode_wide(&sell_pos.encode()), Some(sell_pos.clone()));

        let be_pos = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 | n1 En P1 | n2 En D Carpenter",
        );
        let be_neg = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 neg | n1 En P1 | n2 En D Carpenter",
        );
        assert!(be_pos.is_wide());
        assert_eq!(be_pos.gist().verb, "Be");
        assert_eq!(be_pos.gist().agent, Who::Person(p(1)));
        assert!(be_pos.contradicts(&be_neg));
        assert!(be_neg.contradicts(&be_pos));

        let like_pos = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 | n1 En P1 | n2 En D Fish",
        );
        let like_neg = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 neg | n1 En P1 | n2 En D Fish",
        );
        assert!(like_pos.is_wide());
        assert_eq!(like_pos.gist().verb, "Like");
        assert_eq!(like_pos.gist().agent, Who::Person(p(1)));
        assert!(like_pos.contradicts(&like_neg));
        assert!(like_neg.contradicts(&like_pos));

        let come_pos = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 source:n2 goal:n3 | n1 En P1 | n2 En D Coast | n3 En unknown",
        );
        let come_neg = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 source:n2 goal:n3 neg | n1 En P1 | n2 En D Coast | n3 En unknown",
        );
        assert!(come_pos.is_wide());
        assert_eq!(come_pos.gist().verb, "Come");
        assert_eq!(come_pos.gist().agent, Who::Person(p(1)));
        assert!(come_pos.contradicts(&come_neg));
        assert!(come_neg.contradicts(&come_pos));

        let promise = parse_wide(
            "mcl1 Promise sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 t:fut | n1 En P1 | n2 En P2 | n3 Nu 5c",
        );
        assert!(promise.is_wide());
        assert_eq!(promise.gist().verb, "Pay");
        assert_eq!(promise.gist().agent, Who::Person(p(1)));
        assert_eq!(promise.gist().patient, Who::Person(p(2)));
        assert_eq!(promise.gist().thing, Stuff::Coins(5));
        assert_eq!(promise.gist().mode, Stance::Fact);

        // Non-claim acts like Greet are rejected.
        let greet = Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 Nx 0+0").unwrap();
        assert_eq!(Gist::of_wide(&greet), Err(vec!["act"]));
    }

    #[test]
    fn held_about_finds_bread_and_baker_from_food_query() {
        let now = GameTime(10 * GameTime::DAY);
        let mut minds = Minds::new(4);

        // Store a wide Held claim that P2 sells Bread at Place(3), plus a 2-hop Baker claim and a question (ignored).
        let sells_bread = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 place:n3 | n1 En P2 | n2 En D Bread | n3 En L3",
        );
        let is_baker = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 | n1 En P2 | n2 En D Baker",
        );
        let asks_food = parse_wide(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 | n1 En asked | n2 En D Food",
        );

        minds.learn_held(p(1), Held::own(sells_bread.clone(), Evidence::Witnessed, Unit::from_percent(90), now));
        minds.learn_held(p(1), Held::own(is_baker.clone(), Evidence::Witnessed, Unit::from_percent(90), now));
        minds.learn_held(p(1), Held::own(asks_food, Evidence::Witnessed, Unit::from_percent(90), now));

        assert_eq!(message_concepts(sells_bread.message()), {
            let mut v = vec![cn("Sell"), cn("Bread")];
            v.sort();
            v
        });

        let recalled = minds.held_about(p(1), &[cn("Food")], &[], 2, now);
        assert_eq!(recalled.len(), 2, "questions must be excluded, bread & baker recalled");
        assert_eq!(recalled[0].held.claim, sells_bread);
        assert_eq!(recalled[0].hop_distance, 1);
        assert_eq!(recalled[0].status, EpistemicStatus::Supported);
        assert_eq!(recalled[1].held.claim, is_baker);
        assert_eq!(recalled[1].hop_distance, 2);
        assert!(recalled[0].score > recalled[1].score);

        // With max_hops = 1, Bread (hop 1) is found and Baker-only (hop 2) is excluded.
        let one_hop = minds.held_about(p(1), &[cn("Food")], &[], 1, now);
        assert_eq!(one_hop.len(), 1);
        assert_eq!(one_hop[0].held.claim, sells_bread);
        assert_eq!(one_hop[0].hop_distance, 1);
    }

    #[test]
    fn contested_and_attributed_status_are_classified() {
        let now = GameTime(8 * GameTime::DAY);
        let mut minds = Minds::new(5);

        let bread_pos = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 place:n3 | n1 En P2 | n2 En D Bread | n3 En L3",
        );
        let bread_neg = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 place:n3 neg | n1 En P2 | n2 En D Bread | n3 En L3",
        );
        let fish_like = parse_wide(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 | n1 En P3 | n2 En D Fish",
        );

        // 1. Firsthand Seen (Witnessed) -> Supported.
        minds.learn_held(p(1), Held::own(bread_pos.clone(), Evidence::Witnessed, Unit::from_percent(95), now));
        let r = minds.held_about(p(1), &[cn("Bread")], &[], 0, now);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].status, EpistemicStatus::Supported);
        let uncontested_score = r[0].score;
        assert!(minds.contradicting_held(p(1), &bread_pos).is_none());

        // 2. Told hearsay -> AttributedOnly.
        let hearsay = Held {
            claim: fish_like.clone(),
            confidence: Unit::from_percent(55),
            evidence: Evidence::Hearsay,
            teller: Some(p(2)),
            via: Some(p(3)),
            hops: 2,
            acquired: now,
            worn: 0,
        };
        minds.learn_held(p(1), hearsay);
        let rf = minds.held_about(p(1), &[cn("Fish")], &[], 0, now);
        assert_eq!(rf.len(), 1);
        assert_eq!(rf[0].status, EpistemicStatus::AttributedOnly);

        // 3. Adding a contradicting claim -> both become Contested and contradicting_held finds the rival.
        let rival = Held {
            claim: bread_neg.clone(),
            confidence: Unit::from_percent(60),
            evidence: Evidence::Told,
            teller: Some(p(4)),
            via: None,
            hops: 1,
            acquired: now,
            worn: 0,
        };
        minds.learn_held(p(1), rival);
        assert_eq!(
            minds.contradicting_held(p(1), &bread_neg).map(|h| &h.claim),
            Some(&bread_pos)
        );
        assert_eq!(
            minds.contradicting_held(p(1), &bread_pos).map(|h| &h.claim),
            Some(&bread_neg)
        );

        let rc = minds.held_about(p(1), &[cn("Bread")], &[], 0, now);
        assert_eq!(rc.len(), 2);
        assert!(rc.iter().all(|item| item.status == EpistemicStatus::Contested));
        let pos_after = rc.iter().find(|item| item.held.claim == bread_pos).unwrap();
        assert_eq!(pos_after.score, uncontested_score - 80);
    }

    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    /// A theft by `who`: two thefts of one victim on one day by two people are rival accounts.
    fn theft(who: u32) -> Claim {
        deed("Steal", p(who), Who::Person(p(9)), Stuff::Coins(5), PlaceId(1), 5)
    }

    /// How one person stands toward a claim: how recall rates it, whom they hold it from (`None` for their own sight)
    /// and whom they hold it no longer from.
    #[derive(Clone, PartialEq, Eq, Debug)]
    struct Seen {
        status: Option<EpistemicStatus>,
        live: Vec<Option<PersonId>>,
        withdrawn: Vec<Option<PersonId>>,
    }

    fn seen(m: &Minds, who: u32, claim: &Claim) -> Seen {
        let status = m.held_about(p(who), &[cn("Steal")], &[], 0, NOW).into_iter().find(|r| r.held.claim == *claim).map(|r| r.status);
        let views = m.sources_of(p(who), claim);
        let tellers = |gone: bool| views.iter().filter(|s| s.withdrawn == gone).map(|s| s.teller).collect::<Vec<_>>();
        Seen { status, live: tellers(false), withdrawn: tellers(true) }
    }

    /// A (0) saw a theft and tells B (1) and C (2); B retells it to C; with `rival`, D (3) tells C another culprit; A takes
    /// it back to B alone; B owes C a correction and gives it; at the end A takes it back to C too. The people as they stand
    /// toward the first account after each of the seven moments, in the order A, B, C, D.
    fn run(rival: bool) -> Vec<[Seen; 4]> {
        let mut m = Minds::new(6);
        m.track_tellings(true);
        let (x, y) = (theft(4), theft(5));
        let all = |m: &Minds| [seen(m, 0, &x), seen(m, 1, &x), seen(m, 2, &x), seen(m, 3, &x)];
        m.learn_held(p(0), Held::own(x.clone(), Evidence::Witnessed, Unit::from_percent(95), NOW));
        let mut steps = vec![all(&m)];
        m.tell_held(p(0), p(1), &x, NOW);
        m.tell_held(p(0), p(2), &x, NOW);
        steps.push(all(&m));
        m.tell_held(p(1), p(2), &x, NOW);
        steps.push(all(&m));
        if rival {
            assert_eq!(m.tell_held(p(3), p(2), &y, NOW).heard, crate::Heard::Doubted);
        }
        steps.push(all(&m));
        let to_b = m.withdraw_held(p(1), p(0), &x, None, NOW);
        assert!(matches!(to_b, crate::Retraction::Withdrawn { .. }), "{to_b:?}");
        steps.push(all(&m));
        assert_eq!(m.deliver_correction(p(1), p(2), NOW), Some(x.clone()), "B owes C what it passed on");
        steps.push(all(&m));
        let to_c = m.withdraw_held(p(2), p(0), &x, None, NOW);
        assert!(matches!(to_c, crate::Retraction::Withdrawn { .. }), "{to_c:?}");
        steps.push(all(&m));
        steps
    }

    #[test]
    fn a_retraction_changes_only_the_listener_it_reaches_and_the_rival_account_stays_retrievable() {
        let a = Seen { status: Some(EpistemicStatus::Supported), live: vec![None], withdrawn: vec![] };
        let none = Seen { status: None, live: vec![], withdrawn: vec![] };
        let told = |status| Seen { status: Some(status), live: vec![Some(p(0))], withdrawn: vec![] };
        let gone = Seen { status: None, live: vec![], withdrawn: vec![Some(p(0))] };
        let heard = told(EpistemicStatus::AttributedOnly);
        let disputed = told(EpistemicStatus::Contested);
        let steps = run(true);
        assert_eq!(steps.len(), 7);
        assert_eq!(steps[0], [a.clone(), none.clone(), none.clone(), none.clone()], "A saw it");
        assert_eq!(steps[1], [a.clone(), heard.clone(), heard.clone(), none.clone()], "A told B and C");
        assert_eq!(steps[2], steps[1], "B retelling to C what C holds adds no source and no standing");
        assert_eq!(steps[3], [a.clone(), heard.clone(), disputed.clone(), none.clone()], "D disagrees with C only");
        assert_eq!(steps[4], [a.clone(), gone.clone(), disputed.clone(), none.clone()], "A retracted to B alone");
        assert_eq!(steps[5], steps[4], "B's correction finds nothing of B's own in C");
        assert_eq!(steps[6], [a.clone(), gone.clone(), gone.clone(), none.clone()], "A retracted to C, whatever D said");
    }

    #[test]
    fn without_the_rival_the_other_listeners_stand_as_they_did() {
        let (with, without) = (run(true), run(false));
        let mut differs = 0;
        for (step, (rival, plain)) in with.iter().zip(&without).enumerate() {
            for who in [0, 1, 3] {
                assert_eq!(rival[who], plain[who], "step {step}: person {who} never heard D");
            }
            differs += usize::from(rival[2] != plain[2]);
        }
        assert_eq!(differs, 3, "C differs exactly while D's account and A's word stand together");
        assert_eq!(without[3][2], without[2][2]);
        assert_eq!(without[4][2], without[3][2], "C was not reached when A retracted to B");
    }

    #[test]
    fn standing_rises_with_an_independent_source_alone_not_with_a_repeat_or_a_retelling() {
        let mut m = Minds::new(6);
        let x = theft(4);
        m.learn_held(p(0), Held::own(x.clone(), Evidence::Witnessed, Unit::from_percent(95), NOW));
        m.tell_held(p(0), p(1), &x, NOW);
        m.tell_held(p(0), p(2), &x, NOW);
        let before = (seen(&m, 2, &x), m.held(p(2), &x).unwrap().confidence);
        assert_eq!(before.0.status, Some(EpistemicStatus::AttributedOnly));
        m.tell_held(p(1), p(2), &x, NOW);
        m.tell_held(p(0), p(2), &x, NOW);
        assert_eq!((seen(&m, 2, &x), m.held(p(2), &x).unwrap().confidence), before, "a retelling and a repeat raise nothing");
        assert_eq!(m.tell_held(p(4), p(2), &x, NOW).heard, crate::Heard::Known);
        assert_eq!(seen(&m, 2, &x).status, Some(EpistemicStatus::Supported));
        assert!(m.held(p(2), &x).unwrap().confidence > before.1);
        assert_eq!(seen(&m, 2, &x).live.len(), 2, "the independent account is a source of its own");
    }
}
