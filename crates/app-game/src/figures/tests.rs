use super::*;
use crate::game::Game;
use art::people::{BodyWear, Held};
use world::items::{Holdings, Item};
use world::Look;

fn game() -> Game {
    Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() })
}

/// A figure to draw: who, their seed and what they do.
struct Dress {
    who: Person,
    seed: u64,
    stance: faces::Stance,
}

fn dress(who: Person) -> Dress {
    Dress { who, seed: 1, stance: faces::Stance::at(0, Action::Idle) }
}

/// A person of the game in one picture of an action, whatever the game says they do.
fn dress_for(g: &Game, who: PersonId, facing: sim::Facing, action: Action, picture: u16) -> Dress {
    let stance = faces::Stance { now: faces::Moment { action, picture }, ..faces::Stance::at(folk::turn_of(facing), action) };
    Dress { who: folk::clad(g, who, action), seed: seed_of(who), stance }
}

fn pixels(d: &Dress, t: i32) -> Vec<u8> {
    faces::figure(&d.who, d.seed, &d.stance, t).cell.px
}

/// The trade at its work makes the motion of that trade; the watchers stand.
#[test]
fn each_trade_has_its_motion() {
    assert_eq!(work_action("smith"), Action::Hammer);
    assert_eq!(work_action("carpenter"), Action::Saw);
    assert_eq!(work_action("tailor"), Action::Sew);
    assert_eq!(work_action("farmer"), Action::Dig);
    assert_eq!(work_action("host"), Action::Tend);
    assert_eq!(work_action("warden"), Action::Idle);
    for &t in world::social::TRADES {
        assert_eq!(work_action(t) == Action::Idle, matches!(t, "newcomer" | "warden" | "acolyte"), "{t}");
    }
}

/// The player's action follows the game: a walk, a run, the swing after a felling, a talk open.
#[test]
fn the_players_action_follows_the_state_of_the_game() {
    let mut g = game();
    let me = g.player;
    assert_eq!(action_of(&g, me, false), Action::Idle);
    assert_eq!(action_of(&g, me, true), Action::Walk);
    g.running = true;
    assert_eq!(action_of(&g, me, true), Action::Run);
    assert_eq!(action_of(&g, me, false), Action::Idle, "running on the spot is a stand");
    g.running = false;
    g.anim = 100;
    g.swing_until = 140;
    assert_eq!(action_of(&g, me, false), Action::Chop);
    g.anim = 140;
    assert_eq!(action_of(&g, me, false), Action::Idle, "the swing ends");
}

/// The blow the player struck shows in their body: the swing at once, then the throw-back when a beast gored
/// them; a blow long past shows nothing. The probe's rows and the picture read the same `action_of`.
#[test]
fn the_players_blows_and_wounds_show() {
    use overmind::Blow;
    let mut g = game();
    let me = g.player;
    g.anim = 500;
    g.struck = Some((0, Blow::Killed, 500));
    assert_eq!(action_of(&g, me, false), Action::Attack);
    g.anim = 520;
    assert_eq!(action_of(&g, me, false), Action::Idle, "a kill leaves only the swing");
    g.struck = Some((0, Blow::Wounded(6), 500));
    g.soc.goods[me.index()].worn = None;
    assert_eq!(action_of(&g, me, false), Action::Hit, "gored: thrown back after the swing");
    g.anim = 560;
    assert_eq!(action_of(&g, me, false), Action::Idle);
    #[cfg(feature = "probe")]
    assert!(crate::probe::state(&g).iter().any(|l| l.starts_with("player") && l.contains("action=idle")), "the player row carries the action");
}

/// Defend, stunned and death have a state (6G4): armour braces against a goring, little health dazes, none lies dead;
/// the same for the people of the town.
#[test]
fn defend_stunned_and_death_follow_health_and_armour() {
    use overmind::Blow;
    let mut g = game();
    let me = g.player;
    g.anim = 500;
    g.struck = Some((0, Blow::Wounded(6), 500 - 20));
    g.soc.goods[me.index()].worn = None;
    assert_eq!(action_of(&g, me, false), Action::Hit, "bare: thrown back");
    g.soc.goods[me.index()].worn = Some(world::items::Item::Coat);
    assert_eq!(action_of(&g, me, false), Action::Defend, "armoured: braced");
    g.struck = None;
    g.soc.health[me.index()] = 5;
    assert_eq!(action_of(&g, me, false), Action::Stunned);
    g.soc.health[me.index()] = 0;
    assert_eq!(action_of(&g, me, false), Action::Death);
    assert_eq!(action_of(&g, me, true), Action::Death, "the dead do not walk");
    let other = PersonId(0);
    g.soc.health[other.index()] = 60;
    let calm = action_of(&g, other, false);
    assert_ne!(calm, Action::Death);
    g.soc.health[other.index()] = 3;
    assert_eq!(action_of(&g, other, false), Action::Stunned);
    g.soc.health[other.index()] = 0;
    assert_eq!(action_of(&g, other, false), Action::Death);
}

/// A person asleep (their routine says so, and they stand) lies down: the action is sleep, the picture is the
/// lying figure, and the probe row says so.
#[test]
fn people_asleep_lie_down() {
    let mut g = game();
    let mut seen = 0;
    for _ in 0..40 {
        for _ in 0..600 {
            g.step();
        }
        for i in 0..g.player.0 {
            let who = PersonId(i);
            let body = g.sim.bodies()[i as usize];
            if body.activity != world::Activity::Sleep || body.moving {
                continue;
            }
            seen += 1;
            assert_eq!(action_of(&g, who, false), Action::Sleep, "person {i}");
            let up = pixels(&dress_for(&g, who, sim::Facing::Down, Action::Idle, 0), 32);
            let down = pixels(&dress_for(&g, who, sim::Facing::Down, Action::Sleep, 0), 32);
            assert_ne!(up, down);
        }
        if seen > 0 {
            break;
        }
    }
    assert!(seen > 0, "somebody sleeps in forty rounds");
}

/// A person drawn lying draws the same way through the game's cache: each action of a fight and of rest is a
/// picture of its own on the canvas.
#[test]
fn each_plight_is_a_picture_of_its_own() {
    let g = game();
    let who = g.player;
    let all = [Action::Attack, Action::Defend, Action::Hit, Action::Stunned, Action::Sleep, Action::Death];
    let pics: Vec<Vec<u8>> = all.iter().map(|&a| pixels(&dress_for(&g, who, sim::Facing::Right, a, 0), 32)).collect();
    for i in 0..pics.len() {
        for j in i + 1..pics.len() {
            assert_ne!(pics[i], pics[j], "{:?} and {:?} are drawn alike", all[i], all[j]);
        }
    }
}

/// A person at their work, standing, shows the motion of their trade, and the picture is not the idle one.
#[test]
fn people_at_work_show_their_trade_and_differ_from_idle() {
    let mut g = game();
    let mut seen = 0;
    for _ in 0..60 {
        for _ in 0..600 {
            g.step();
        }
        for i in 0..g.player.0 {
            let who = PersonId(i);
            let body = g.sim.bodies()[i as usize];
            if body.activity != world::Activity::Work || body.moving || !g.with_player(who) {
                continue;
            }
            let want = work_action(&g.sim.world().person(who).trade);
            assert_eq!(action_of(&g, who, false), want, "person {i}");
            if want != Action::Idle {
                seen += 1;
                let idle = dress_for(&g, who, sim::Facing::Right, Action::Idle, 0);
                let work: Vec<Vec<u8>> = (0..4).map(|n| pixels(&dress_for(&g, who, sim::Facing::Right, want, n * 3), 32)).collect();
                assert!(work.iter().any(|w| *w != pixels(&idle, 32)), "{want:?} differs from idle");
                assert!(work.iter().any(|w| *w != work[0]), "{want:?} moves");
            }
        }
        if seen > 0 {
            break;
        }
    }
    assert!(seen > 0, "somebody was seen at work");
}

/// The player's frames: the walk, the run and the chop each draw their own figure.
#[test]
fn walk_run_and_chop_draw_different_figures() {
    let g = game();
    let me = g.player;
    let pic = |a: Action, picture: u16| pixels(&dress_for(&g, me, sim::Facing::Right, a, picture), 32);
    assert_ne!(pic(Action::Walk, 1), pic(Action::Run, 1));
    assert_ne!(pic(Action::Walk, 1), pic(Action::Chop, 2));
    assert_ne!(pic(Action::Idle, 0), pic(Action::Talk, 1));
}

#[test]
fn each_expression_of_the_game_has_its_own_face() {
    let moods: Vec<Mood> = [Expression::Content, Expression::Neutral, Expression::Worried, Expression::Angry, Expression::Wary].into_iter().map(mood_of).collect();
    assert_eq!(moods, [Mood::Smile, Mood::Neutral, Mood::Surprise, Mood::Frown, Mood::Wary]);
    // Each mood draws its own face in the figure, seen in a room from close to its own height; the calm one is the neutral face.
    let bare = person_of(PersonId(4), Look { skin: 1, hair: 2, hair_style: 0, cloth: 3, build: 1 }, 30, &Holdings::default());
    let face = |who| pixels(&Dress { stance: faces::Stance { indoors: true, ..faces::Stance::at(0, Action::Idle) }, ..dress(who) }, 64);
    let calm = face(bare);
    for m in moods {
        assert_eq!(face(Person { mood: m, ..bare }) == calm, m == Mood::Neutral, "{m:?} draws its own face");
    }
}

#[test]
fn equipment_worn_and_held_maps_to_its_layers() {
    let look = Look { skin: 1, hair: 2, hair_style: 0, cloth: 3, build: 1 };
    let bare = person_of(PersonId(4), look, 30, &Holdings::default());
    assert_eq!((bare.held, bare.body), (Held::Nothing, BodyWear::Nothing));
    for (item, held) in [(Item::Knife, Held::Knife), (Item::Spear, Held::Spear), (Item::Bow, Held::Bow)] {
        let p = person_of(PersonId(4), look, 30, &Holdings { wielded: Some(item), ..Default::default() });
        assert_eq!((p.held, Person { held: Held::Nothing, ..p }), (held, bare), "{item:?} changes the held layer only");
    }
    for (item, body) in [(Item::Jerkin, BodyWear::Jerkin), (Item::Coat, BodyWear::Mail)] {
        let p = person_of(PersonId(4), look, 30, &Holdings { worn: Some(item), ..Default::default() });
        assert_eq!((p.body, Person { body: BodyWear::Nothing, ..p }), (body, bare), "{item:?} changes the body layer only");
    }
    // What cannot be held or worn changes nothing.
    assert_eq!(person_of(PersonId(4), look, 30, &Holdings { wielded: Some(Item::Bread), ..Default::default() }), bare);
    assert_ne!(pixels(&dress(bare), 32), pixels(&dress(Person { held: Held::Knife, ..bare }), 32));
}

#[test]
fn the_card_follows_what_the_player_holds_at_once() {
    let mut g = game();
    let before = crate::side::focus::model(&g).portrait.unwrap();
    assert_eq!(before, crate::side::focus::model(&g).portrait.unwrap());
    g.soc.goods[g.player.index()].wielded = Some(Item::Knife);
    let after = crate::side::focus::model(&g).portrait.unwrap();
    assert_ne!(before, after, "a knife in the hand shows on the card");
    assert_eq!(of(&g, g.player).held, Held::Knife);
    g.soc.goods[g.player.index()].wielded = None;
    assert_eq!(before, crate::side::focus::model(&g).portrait.unwrap(), "put away, the card is as it was");
}

#[test]
fn the_chat_portrait_is_ten_by_ten_and_clear_of_nothing() {
    let g = game();
    let c = chip(g.portraits, &of(&g, PersonId(3)), seed_of(PersonId(3)), 10);
    assert_eq!((c.w, c.px.len()), (10, 100));
    assert!(c.px.iter().all(|&p| p != 255));
    assert_ne!(c, chip(g.portraits, &of(&g, PersonId(4)), seed_of(PersonId(4)), 10));
}

/// The bust is a square of the size asked for, and what the person holds and wears is on it.
#[test]
fn the_bust_has_the_size_asked_for_and_shows_what_is_held_and_worn() {
    let mut g = game();
    let me = g.player;
    g.soc.goods[me.index()].worn = None;
    let bare = bust(g.portraits, &of(&g, me), seed_of(me), 72, Motion::default());
    assert_eq!((bare.w, bare.px.len()), (72, 72 * 72));
    assert_eq!(bust(g.portraits, &of(&g, me), seed_of(me), 48, Motion::default()).px.len(), 48 * 48);
    assert_eq!(bust(g.portraits, &of(&g, me), seed_of(me), 96, Motion::default()).w, 96);
    let goods = &mut g.soc.goods[me.index()];
    goods.add(Item::Spear, 1);
    goods.wielded = Some(Item::Spear);
    let armed = bust(g.portraits, &of(&g, me), seed_of(me), 72, Motion::default());
    assert_ne!(bare, armed, "the spear is on the portrait");
    let goods = &mut g.soc.goods[me.index()];
    goods.add(Item::Jerkin, 1);
    goods.worn = Some(Item::Jerkin);
    assert_ne!(armed, bust(g.portraits, &of(&g, me), seed_of(me), 72, Motion::default()), "the jerkin is on the portrait");
}

/// The largest bust is drawn once for its key and kept: the second call draws nothing new, and each size is its own key.
#[test]
fn the_96_px_bust_is_cached_by_its_size() {
    let g = game();
    let me = g.player;
    let (_, d0) = cache_state();
    let a = bust(g.portraits, &of(&g, me), seed_of(me), 96, Motion::default());
    let (n1, d1) = cache_state();
    assert_eq!(d1, d0 + 1, "one draw for the new key");
    assert_eq!(a, bust(g.portraits, &of(&g, me), seed_of(me), 96, Motion::default()));
    assert_eq!(cache_state(), (n1, d1), "the same key is not drawn again");
    bust(g.portraits, &of(&g, me), seed_of(me), 72, Motion::default());
    assert_eq!(cache_state().1, d1 + 1, "another size is another key");
}

/// The mouth on the card moves while its owner says their line and is still after it, and a hint in between does not cut
/// it short; another person's mouth does not move, and a sleeper's eyes are shut.
#[test]
fn the_card_of_a_speaker_says_the_line() {
    let mut g = game();
    let folk = |g: &Game, sleep: bool| -> Vec<PersonId> {
        let all = (0..g.sim.bodies().len() as u32).map(PersonId);
        all.filter(|p| *p != g.player && (g.sim.bodies()[p.index()].activity == world::Activity::Sleep) == sleep).collect()
    };
    let asleep = folk(&g, true)[0];
    assert_eq!(motion_of(&g, asleep).lids, 2, "a sleeper has their eyes shut");
    g.sim.advance(10 * 3600);
    let awake = folk(&g, false);
    let (who, other) = (awake[0], awake[1]);
    g.side.tick(&g.lines);
    use crate::lines::{Line, Source, Thread};
    let line = |text: &str| Line { day: 0, second: 0, thread: Thread::Here, source: Source::Heard, speaker: Some(who), text: text.to_string(), claim: None };
    g.lines.push(line("Hello! I sold the bread to Bran."));
    g.side.tick(&g.lines);
    g.lines.push(Line { thread: Thread::Hints, source: Source::Hint, speaker: None, ..line("H shows the hints") });
    let mut mouths = std::collections::BTreeSet::new();
    let mut last = motion_of(&g, who);
    for _ in 0..600 {
        g.side.tick(&g.lines);
        last = motion_of(&g, who);
        mouths.insert(format!("{:?}", last.mouth));
        assert_eq!(motion_of(&g, other).mouth, faces::Mouth::Rest);
    }
    assert!(mouths.len() >= 5, "{mouths:?}");
    assert_eq!(last.mouth, faces::Mouth::Rest, "the line is said");
    g.soc.health[who.index()] = 0;
    assert_eq!(motion_of(&g, who).lids, 2, "the dead have their eyes shut");
}
