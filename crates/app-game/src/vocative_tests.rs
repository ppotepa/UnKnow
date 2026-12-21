//! Packet U10: the typed line is addressed by plain language. A name the player knows, or a
//! description of someone in reach, at either end of a sentence, makes that person the addressee;
//! a greeting to nobody in particular has no addressee.

use crate::game::Game;
use crate::known::How;
use crate::side::say::slash;
use kernel::PersonId;
use town::organic::SpeechTarget;

/// A game with the player one tile from an outdoor townsperson, who is not yet known by name.
fn beside_someone() -> (Game, PersonId) {
    let mut g = crate::session(&crate::parse_options(&[]), false);
    g.hints_on = false;
    let a = (0..g.player.0)
        .map(PersonId)
        .find(|&p| g.sim.bodies()[p.index()].inside.is_none())
        .expect("nobody is outdoors");
    let at = g.tile_of(a);
    g.x = (at.x + 1) * g.tile + g.tile / 2;
    g.y = at.y * g.tile + g.tile / 2;
    g.sim.set_player(g.player_tile());
    (g, a)
}

fn target_of_last(g: &Game) -> SpeechTarget {
    g.life.chat().emissions().last().expect("an emission").target
}

#[test]
fn a_known_name_at_the_start_or_end_addresses_the_line() {
    let (mut g, a) = beside_someone();
    g.known.introduce(a, How::Greeted, 0);
    let first = g.sim.world().person(a).name.split(' ').next().unwrap().to_string();
    assert_eq!(slash::vocative(&g, &format!("{first}, do you have flour?")), Some(a));
    assert_eq!(slash::vocative(&g, &format!("Do you have flour, {first}?")), Some(a));
    assert_eq!(slash::vocative(&g, &format!("Hey {first}!")), Some(a));
    g.send(&format!("{first}, how is the weather today?")).expect("the line went");
    assert_eq!(target_of_last(&g), SpeechTarget::Person(a));
}

#[test]
fn a_description_of_someone_in_reach_addresses_the_line() {
    let (mut g, a) = beside_someone();
    // What a player would say of them: the last words of the full description ("stranger in red").
    let full = g.known.describe(g.sim.world(), a);
    let words: Vec<&str> = full.split(' ').collect();
    let look = words[words.len().saturating_sub(3)..].join(" ");
    assert_eq!(slash::vocative(&g, &format!("Excuse me, {look}")), Some(a), "{full}");
    assert_eq!(slash::vocative(&g, &format!("Hey, {look}!")), Some(a));
    g.send(&format!("Excuse me, {look}. How is the weather today?")).expect("the line went");
    assert_eq!(target_of_last(&g), SpeechTarget::Person(a));
}

#[test]
fn a_name_the_player_has_not_learnt_addresses_nobody() {
    let (mut g, a) = beside_someone();
    let first = g.sim.world().person(a).name.split(' ').next().unwrap().to_string();
    assert_eq!(slash::vocative(&g, &format!("{first}, do you have flour?")), None);
    g.send(&format!("{first}, do you have flour?")).expect("the line went");
    assert_ne!(target_of_last(&g), SpeechTarget::Person(a));
}

#[test]
fn a_plain_greeting_has_no_addressee() {
    let (mut g, _) = beside_someone();
    assert_eq!(slash::vocative(&g, "Hello"), None);
    assert_eq!(slash::vocative(&g, "Good day"), None);
    g.send("Hello").expect("the line went");
    assert!(!matches!(target_of_last(&g), SpeechTarget::Person(_)));
}

#[test]
fn the_same_seed_gives_the_same_lines_twice() {
    let run = || {
        let (mut g, a) = beside_someone();
        g.known.introduce(a, How::Greeted, 0);
        let first = g.sim.world().person(a).name.split(' ').next().unwrap().to_string();
        g.send("Hello").expect("the line went");
        g.send(&format!("{first}, a loaf please")).expect("the line went");
        for _ in 0..1500 {
            g.step();
        }
        g.life.chat().emissions().iter().map(|e| (e.speaker, e.surface.clone())).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}
