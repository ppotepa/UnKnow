//! The last two pinned scenes: a neighbour's approach in the winter demo and the view of a talk in each band.

use super::*;

/// A neighbour's approach in the winter demo, accepted or refused.
pub(super) fn scene_neighbour(p: &mut Pins, seed: u64, yes: bool, whole: bool) {
    let args: Vec<String> = ["--seed", &seed.to_string(), "--demo", "evening"].iter().map(|s| s.to_string()).collect();
    let mut g = crate::session(&crate::parse_options(&args), true);
    let label = format!("neighbour {} s{seed}", if yes { "accepted" } else { "refused" });
    let mut script = String::new();
    let Some(who) = g.nearest() else { return observe(p, &label, &mut g, whole, "nobody near", &[]) };
    let now = g.sim.now();
    let claim = Gist::new("Frighten").patient(Who::Person(who)).at(world::Site::At(g.place_here())).on(world::Moment::Day(now.day() as u32));
    let b = Belief { claim, evidence: Evidence::Witnessed, confidence: Unit::ONE, acquired: now, teller: None, via: None, hops: 0, worn: 0 };
    g.soc.minds.learn(who, b);
    g.key(Key::Cancel, true);
    g.neighbour_approach();
    let pending = g.winter.as_ref().and_then(|w| w.approaches.pending());
    let _ = writeln!(script, "pending={:?}", pending.as_ref().map(|a| (a.who, spell(&g, a.subject.gist()))));
    if pending.is_some() {
        let _ = crate::scenario::run(&mut g, if yes { "choose:Hear" } else { "choose:Refuse" });
    }
    let _ = writeln!(script, "holds={} conv={}", g.soc.minds.holds(g.player, &claim).is_some(), g.conv.is_some());
    for _ in 0..30 {
        g.step();
    }
    observe(p, &label, &mut g, whole, &script, &[claim]);
}

/// A telling in the player's view at one band.
pub(super) fn scene_view(p: &mut Pins, seed: u64, want: Band, whole: bool) {
    let mut g = noon(seed);
    let label = format!("view {want:?} s{seed}");
    let Some((a, b)) = pair(&g) else { return observe(p, &label, &mut g, whole, "no pair", &[]) };
    let Some(claim) = news(&mut g, a, b) else { return observe(p, &label, &mut g, whole, "no news", &[]) };
    let probe = Talk { speaker: a, other: b, claim: overmind::claim_of(&claim), sentence: String::new(), born: 0, until: 1, began: g.sim.now(), mark: 0, event: None, caught: Band::Out };
    let at = g.tile_of(a);
    let mut staged = false;
    'find: for r in 0i32..=16 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let (px, py) = (at.x + dx, at.y + dy);
                (g.x, g.y) = (px * g.tile + g.tile / 2, py * g.tile + g.tile * 3 / 4);
                if g.band(&probe) == want {
                    staged = true;
                    break 'find;
                }
            }
        }
    }
    let mut script = format!("staged={staged}\n");
    let told = g.pass_on(a, b, None);
    let _ = writeln!(script, "told={}", spell_opt(&g, &told));
    if let Some(t) = g.hearing.talks.last() {
        for band in [Band::Out, Band::Far, Band::Middle, Band::Near] {
            let _ = writeln!(script, "shown {band:?}: {:?}", g.shown(t, band));
        }
        let _ = writeln!(script, "visible={:?}", g.visible_talks().map(|(b, t)| (b, t.mark)).collect::<Vec<_>>());
    }
    let (near, part) = g.ear();
    let _ = writeln!(script, "ear {near} {part}");
    for steps in 0..14 {
        for loud in [-1, 0, 1] {
            let _ = write!(script, "{:?} ", band_for(steps, (near, part), loud));
        }
    }
    script.push('\n');
    g.hear_step();
    for _ in 0..20 {
        g.step();
    }
    let told: Vec<Gist> = told.into_iter().chain(Some(claim)).collect();
    observe(p, &label, &mut g, whole, &script, &told);
}
