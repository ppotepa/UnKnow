//! Two who talk: who is with whom, what each holds toward the other, and how far they have turned to each other.
//!
//! Nobody is moved for it (decision 476): the picture turns the two where the simulation has them.

use super::{Folk, Sight, Stance, Track};
use crate::game::Game;
use art::people::Action;
use faces::folk::{Bond, With};
use kernel::PersonId;
use std::collections::BTreeMap;
use world::built::UNIT;

/// How far apart two who talk are shown together, in metres.
const NEAR: f64 = 0.8;
const FAR: f64 = 2.2;
/// The steps of the game that turning to each other takes, and turning back.
pub(super) const ALL: u8 = 32;
/// What one holds is told in steps of so many percent: what comes and goes by one makes no new pose.
const GRAIN: f64 = 10.0;

/// The one a person is with in the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Company {
    pub other: u32,
    /// How far they have turned to each other, 0 to `ALL`.
    pub share: u8,
}

/// Whether who does this stands free and can turn to another.
pub(super) fn free(action: Action) -> bool {
    matches!(action, Action::Idle | Action::Talk | Action::Listen)
}

/// The one the player talks with: in the menu, or with typed lines.
fn partner(g: &Game) -> Option<PersonId> {
    let typed = || g.typed_talk().then(|| g.life.chat().engaged(g.player)).flatten();
    // who is seen face to face is turned to from the first frame, before the town has taken up the talk
    g.conv.as_ref().map(|c| c.who).or_else(|| g.face_to_face()).or_else(typed)
}

/// Who of those shown now is with whom, both ways: first the player with the one they talk with, then the talks of the
/// others from the oldest on, then who is taken up with whom in the talks of typed speech, which are not among those.
/// Each is in one pair at the most, and only if `stands` says for both that they stand free.
pub(super) fn pairs(g: &Game, metre: f64, now: &[(PersonId, Sight)], stands: &[bool]) -> BTreeMap<u32, u32> {
    let shown: BTreeMap<u32, &Sight> = now.iter().zip(stands).filter(|(_, stands)| **stands).map(|((who, sight), _)| (who.0, sight)).collect();
    let near = |a: PersonId, b: PersonId| {
        let (Some(a), Some(b)) = (shown.get(&a.0), shown.get(&b.0)) else { return false };
        let of = |a: i32, b: i32| f64::from(a - b) / f64::from(UNIT) * metre;
        let gap = of(a.spot.x, b.spot.x).hypot(of(a.spot.y, b.spot.y));
        a.spot.floor == b.spot.floor && (NEAR..=FAR).contains(&gap)
    };
    let mut talks: Vec<_> = g.visible_talks().map(|(_, t)| (t.born, t.speaker, t.other)).collect();
    talks.sort_unstable_by_key(|&(born, a, b)| (born, a.0, b.0));
    let engaged = |who: u32| g.life.chat().engaged(PersonId(who));
    let taken = shown.keys().filter(|&&who| who != g.player.0).filter_map(|&who| {
        let other = engaged(who).filter(|b| who < b.0 && engaged(b.0) == Some(PersonId(who)))?;
        Some((PersonId(who), other))
    });
    let mut out = BTreeMap::new();
    for (a, b) in partner(g).into_iter().map(|who| (g.player, who)).chain(talks.into_iter().map(|(_, a, b)| (a, b))).chain(taken) {
        if a != b && !out.contains_key(&a.0) && !out.contains_key(&b.0) && near(a, b) {
            out.extend([(a.0, b.0), (b.0, a.0)]);
        }
    }
    out
}

/// What `from` holds toward `to`. The game knows no feelings of the player: they are only as familiar with the other as
/// the other is with them.
pub(super) fn bond(g: &Game, from: PersonId, to: PersonId) -> Bond {
    let grain = |percent: f64, least: f64| ((percent / GRAIN).round() * GRAIN).clamp(least, 100.0);
    let felt = |from: PersonId, to: PersonId| {
        let plain = g.soc.minds.relation(from, to);
        let mut bond = Bond { familiarity: f64::from(plain.familiarity), liking: f64::from(plain.liking), trust: f64::from(plain.trust), ..Bond::default() };
        if let Some(r) = g.soc.relation_view(from, to) {
            let share = |u: kernel::Unit| f64::from(u.0) / f64::from(kernel::Unit::ONE.0) * 100.0;
            bond.respect = f64::from(r.respect.0) / f64::from(kernel::Fx::ONE.0) * 100.0;
            (bond.fear, bond.hostility, bond.resentment) = (share(r.fear), share(r.hostility), share(r.resentment));
        }
        bond
    };
    if from == g.player {
        return Bond { familiarity: grain(felt(to, from).familiarity, 0.0), ..Bond::default() };
    }
    let b = felt(from, to);
    Bond {
        familiarity: grain(b.familiarity, 0.0),
        liking: grain(b.liking, -100.0),
        trust: grain(b.trust, -100.0),
        respect: grain(b.respect, -100.0),
        fear: grain(b.fear, 0.0),
        hostility: grain(b.hostility, 0.0),
        resentment: grain(b.resentment, 0.0),
    }
}

/// How two go on after `steps` steps: they turn to each other while they talk and back when they do not, never while one
/// of them passes over from one action to another. Nothing when they are done with each other.
fn onward(share: u8, talk: bool, calm: bool, steps: u64) -> Option<u8> {
    let by = if calm { steps.min(u64::from(ALL)) as u8 } else { 0 };
    let share = if talk { share.saturating_add(by).min(ALL) } else { share.saturating_sub(by) };
    (talk || share > 0).then_some(share)
}

impl Track {
    /// What one who is turned to another is still shown doing while they turn back, when they go to work where they
    /// stand. Who is struck, strikes or walks does not wait.
    pub(super) fn held(&self, now: Sight) -> Option<Action> {
        use Action::{Chop, Dig, Hammer, Saw, Serve, Sew, Tend};
        let works = matches!(now.action, Hammer | Dig | Tend | Serve | Saw | Sew | Chop);
        let turned = self.pair.is_some_and(|pair| pair.share > 0) && free(self.last.action);
        (works && turned && self.last.spot == now.spot).then_some(self.last.action)
    }
}

impl Folk {
    /// Takes the pairs on to this frame: `met` says who talks with whom, `stands` who stands free, `steps` with each stance
    /// how many steps passed. The two of a pair are always equally far. For each person the one to show them with.
    pub(super) fn keep_company(&mut self, g: &Game, now: &[(PersonId, Sight)], stands: &[bool], met: &BTreeMap<u32, u32>, stances: &[(Stance, u64)]) -> Vec<Option<With>> {
        let mut on: BTreeMap<u32, Option<Company>> = BTreeMap::new();
        let place: BTreeMap<u32, usize> = now.iter().enumerate().map(|(i, (who, _))| (who.0, i)).collect();
        let pair_of = |tracks: &BTreeMap<u32, Track>, who: u32| tracks.get(&who).and_then(|track| track.pair);
        for (i, &(who, _)) in now.iter().enumerate() {
            let old = pair_of(&self.tracks, who.0);
            // a new other only when both are done with who they were with
            let begun = || met.get(&who.0).filter(|other| pair_of(&self.tracks, **other).is_none()).map(|&other| Company { other, share: 0 });
            let next = old.or_else(begun).and_then(|pair| {
                let k = *place.get(&pair.other)?;
                let named = pair_of(&self.tracks, pair.other).map(|p| p.other);
                // who goes, sits down or is out of sight lets go at once
                if !stands[i] || !stands[k] || named != old.map(|_| who.0) {
                    return None;
                }
                let calm = stances[i].0.from.is_none() && stances[k].0.from.is_none();
                let share = onward(pair.share, met.get(&who.0) == Some(&pair.other), calm, stances[i].1.min(stances[k].1))?;
                Some(Company { share, ..pair })
            });
            on.insert(who.0, next);
        }
        for (who, pair) in &on {
            if let Some(track) = self.tracks.get_mut(who) {
                track.pair = *pair;
            }
        }
        now.iter()
            .map(|&(who, _)| {
                let pair = on[&who.0]?;
                // only toward the player: one still turning away from another is not met yet
                let met = self.met == Some(who) && pair.other == g.player.0;
                Some(With { id: pair.other, bond: bond(g, who, PersonId(pair.other)), share: f64::from(pair.share) / f64::from(ALL), met })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bubbles::{Band, Talk};
    use setting::Spot;

    /// A town about noon, and three people of its streets whom the player beside them sees and hears.
    fn town() -> (Game, [PersonId; 3]) {
        for seed in 1..20 {
            let mut g = Game::new(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
            g.sim.advance(6 * 3600);
            g.observing = true;
            let out: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside().is_none()).collect();
            for &a in &out {
                g.stand_on(g.tile_of(a));
                let near: Vec<PersonId> = out.iter().copied().filter(|&p| g.with_player(p) && g.tile_of(p).steps_to(g.player_tile()) <= 4).collect();
                if let [a, b, c, ..] = near[..] {
                    return (g, [a, b, c]);
                }
            }
        }
        panic!("three people near each other in some town");
    }

    /// One tells another something, begun at step `born`.
    fn tell(g: &mut Game, speaker: PersonId, other: PersonId, born: u64) {
        let claim = crate::claims::asks_about(speaker, other);
        let (began, until) = (g.sim.now(), g.age + crate::bubbles::SHOW);
        g.hearing.talks.push(Talk { speaker, other, claim, sentence: "So.".into(), born, until, began, mark: born as u32, event: None, caught: Band::Out });
    }

    /// People in a row on the street, so many hundredths of a tile apart.
    fn row(who: &[PersonId], apart: i32) -> Vec<(PersonId, Sight)> {
        let at = |i: usize| Spot { floor: setting::Floor::Out, x: i as i32 * apart * UNIT / 100, y: 0 };
        who.iter().enumerate().map(|(i, &who)| (who, Sight { at: 0, spot: at(i), turn: 0, action: Action::Talk })).collect()
    }

    #[test]
    fn who_is_in_two_talks_is_in_the_older_one_and_who_does_not_stand_free_in_none() {
        let (mut g, [a, b, c]) = town();
        tell(&mut g, b, c, 9);
        tell(&mut g, a, b, 4);
        assert_eq!(g.visible_talks().count(), 2);
        let now = row(&[a, b, c, g.player], 100);
        let of = |g: &Game, now: &[(PersonId, Sight)], stands: [bool; 4]| pairs(g, 1.2, now, &stands);
        let first = of(&g, &now, [true; 4]);
        assert_eq!(first, BTreeMap::from([(a.0, b.0), (b.0, a.0)]));
        assert_eq!(first, of(&g, &now, [true; 4]), "the same twice");
        assert_eq!(of(&g, &now, [false, true, true, true]), BTreeMap::from([(b.0, c.0), (c.0, b.0)]));
        assert!(of(&g, &now, [true, false, true, true]).is_empty());
        // three metres apart, and half a metre
        assert!(of(&g, &row(&[a, b, c, g.player], 250), [true; 4]).is_empty());
        assert!(of(&g, &row(&[a, b, c, g.player], 40), [true; 4]).is_empty());
        // on another floor
        let mut apart = row(&[a, b, c, g.player], 100);
        apart[1].1.spot.floor = setting::Floor::In { place: kernel::PlaceId(1), level: 0 };
        assert!(of(&g, &apart, [true; 4]).is_empty());
        // the player's talk comes before all others
        g.begin_menu_talk(c);
        assert_eq!(partner(&g), Some(c));
        let theirs = of(&g, &now, [true; 4]);
        assert_eq!(theirs, BTreeMap::from([(a.0, b.0), (b.0, a.0), (c.0, g.player.0), (g.player.0, c.0)]));
    }

    #[test]
    fn the_player_is_as_familiar_as_the_other_is_with_them_and_feels_nothing_more() {
        let (g, [a, b, _]) = town();
        for (from, to) in [(a, b), (b, a), (a, g.player), (g.player, a)] {
            let b = bond(&g, from, to);
            assert!([b.familiarity, b.fear, b.hostility, b.resentment].iter().all(|x| (0.0..=100.0).contains(x)));
            assert!([b.liking, b.trust, b.respect].iter().all(|x| (-100.0..=100.0).contains(x)));
        }
        let mine = bond(&g, g.player, a);
        assert_eq!(mine, Bond { familiarity: bond(&g, a, g.player).familiarity, ..Bond::default() });
    }

    #[test]
    fn a_share_goes_up_in_a_talk_and_down_after_it() {
        assert_eq!(onward(0, true, true, 1), Some(1));
        assert_eq!(onward(31, true, true, 5), Some(ALL));
        assert_eq!(onward(7, true, false, 1), Some(7), "not while somebody passes over");
        assert_eq!(onward(7, false, true, 3), Some(4));
        assert_eq!(onward(1, false, true, 1), None);
        assert_eq!(onward(0, true, false, 1), Some(0));
    }

    #[test]
    fn who_goes_back_to_work_turns_back_first_and_who_is_struck_does_not_wait() {
        let (g, [a, b, _]) = town();
        let (_, sight) = row(&[a], 100)[0];
        let mut track = Track::new(super::super::clad(&g, a, sight.action), 1, None, sight);
        let to = |action: Action| Sight { action, ..sight };
        assert_eq!(track.held(to(Action::Hammer)), None, "with nobody");
        track.pair = Some(Company { other: b.0, share: ALL });
        assert_eq!(track.held(to(Action::Hammer)), Some(Action::Talk));
        assert_eq!([Action::Hit, Action::Walk, Action::Idle].map(|action| track.held(to(action))), [None; 3]);
        let away = Spot { x: sight.spot.x + 1, ..sight.spot };
        assert_eq!(track.held(Sight { spot: away, ..to(Action::Hammer) }), None);
        track.pair = Some(Company { other: b.0, share: 0 });
        assert_eq!(track.held(to(Action::Hammer)), None, "turned back");
    }

    /// The two of a talk go through it step by step as the picture does, and one of them leaves.
    #[test]
    fn two_turn_together_and_who_goes_lets_go_at_once() {
        let (g, [a, b, c]) = town();
        let now = row(&[a, b, c], 100);
        let mut folk = Folk::default();
        for &(who, sight) in &now {
            let look = super::super::clad(&g, who, sight.action);
            folk.tracks.insert(who.0, Track::new(look, 1, None, sight));
        }
        let still = [(Stance::at(0, Action::Talk), 1); 3];
        let met = BTreeMap::from([(a.0, b.0), (b.0, a.0)]);
        let shares = |with: &[Option<With>]| [0, 1, 2].map(|i| with[i].map(|w| (w.id, (w.share * 32.0).round() as u8)));
        for step in 1..=40 {
            let with = folk.keep_company(&g, &now, &[true; 3], &met, &still);
            let share = step.min(32);
            assert_eq!(shares(&with), [Some((b.0, share)), Some((a.0, share)), None]);
        }
        // the talk is over, and another has begun with a third
        let next = BTreeMap::from([(b.0, c.0), (c.0, b.0)]);
        for step in 1..32 {
            let with = folk.keep_company(&g, &now, &[true; 3], &next, &still);
            assert_eq!(shares(&with), [Some((b.0, 32 - step)), Some((a.0, 32 - step)), None]);
        }
        assert_eq!(shares(&folk.keep_company(&g, &now, &[true; 3], &next, &still)), [None; 3]);
        let with = folk.keep_company(&g, &now, &[true; 3], &next, &still);
        assert_eq!(shares(&with), [None, Some((c.0, 1)), Some((b.0, 1))]);
        let with = folk.keep_company(&g, &now, &[true, true, false], &next, &still);
        assert_eq!(shares(&with), [None; 3]);
    }
}
