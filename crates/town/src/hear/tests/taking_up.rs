//! Tests of the hearing of a taking-up: counters, agreement and what is written at the tick.

use super::*;

/// A town of `seed`, its inn's host at work in the inn, and the player at the host's counter: the set-up of
/// the speech tests, with organic speech.
pub(super) fn counter(seed: u64) -> (Sim, Society, Board, Life, PersonId, PersonId) {
    let h = Unit::HALF;
    let persona = Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
    let board = Board::on_square(&world);
    let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
    let inn = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
    let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
    let player = PersonId(world.people.len() as u32);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    life.one_purse(&mut soc);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    for _ in 0..(24 * 60) {
        if sim.bodies()[host.index()].inside() == Some(inn) {
            break;
        }
        sim.advance(60);
    }
    stand_by(&sim, &mut life, host, player);
    (sim, soc, board, life, host, player)
}

/// The player at two tiles from `host`, where the host stands now.
pub(super) fn stand_by(sim: &Sim, life: &mut Life, host: PersonId, player: PersonId) {
    let at = crate::speech::resident_stands(sim)[host.index()];
    life.set_visitors(vec![Stand { who: player, ..at }], 0);
}

/// Lets game seconds pass, a second at a time, and returns the replies spoken.
pub(super) fn pass(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life, seconds: u32) -> Vec<Spoken> {
    let mut out = Vec::new();
    for _ in 0..seconds {
        sim.advance(1);
        let mut cx = Ctx { sim: &mut *sim, soc: &mut *soc, board: &mut *board };
        life.tick(&mut cx);
        out.extend(life.take_speech().into_iter().map(|s| s.0));
    }
    out
}

/// The player says `text` to `to`, and the replies to the player within the wait.
pub(super) fn say_to(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life, player: PersonId, to: PersonId, text: &str) -> Vec<Spoken> {
    let id = life.chat.fresh_id();
    let from = life.chat().visitors()[0];
    let u = Utter { id, speaker: player, from, text: text.to_string(), volume: Volume::Say, to: Some(to) };
    let mut cx = Ctx { sim: &mut *sim, soc: &mut *soc, board: &mut *board };
    life.say(u, &mut cx);
    pass(sim, soc, board, life, 14).into_iter().filter(|s| s.utter.to == Some(player)).collect()
}

fn check_a_fact_told_comes_back(seed: u64, day_later: bool) {
    let (mut sim, mut soc, mut board, mut life, host, player) = counter(seed);
    let other = PersonId((host.0 + 1) % sim.world().people.len() as u32);
    soc.minds.adjust(host, other, 60, 0, 0);
    let name = sim.world().people[other.index()].name.split_whitespace().next().expect("a name").to_string();
    // Told today, and asked the same day: the question has no day, so the telling covers it.
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, &format!("I gave {name} the bread today."));
    let asked = format!("Did I give {name} the bread?");
    let first = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, &asked);
    let first = first.first().unwrap_or_else(|| panic!("seed {seed}: the host answers"));
    assert_eq!(first.plan.utt.act, Act::Assert, "seed {seed}: {first:?}");
    assert_ne!(first.plan.certainty, Certainty::DontKnow, "seed {seed}: it is recalled: {first:?}");
    if day_later {
        // A day later, asked again: the same answer, with the host brought back to the counter.
        pass(&mut sim, &mut soc, &mut board, &mut life, 24 * 60 * 60);
        stand_by(&sim, &mut life, host, player);
        let later = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, &asked);
        let later = later.first().unwrap_or_else(|| panic!("seed {seed}: the host answers a day later"));
        assert_ne!(later.plan.certainty, Certainty::DontKnow, "seed {seed}: still recalled a day later: {later:?}");
    }
    // A person never told of is still "I don't know".
    let unknown = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Did I give Mira the bread?");
    assert!(!unknown.is_empty() && unknown.iter().all(|s| s.plan.certainty == Certainty::DontKnow), "seed {seed}: {unknown:?}");
}

/// Told today, asked today.
#[test]
fn a_fact_told_to_a_villager_comes_back_short() {
    check_a_fact_told_comes_back(1, false);
}

mod slow {
    use super::*;

    #[test]
    fn a_fact_told_to_a_villager_comes_back() {
        golden::par(vec![1u64, 2, 3], |seed| check_a_fact_told_comes_back(seed, true));
    }
}

#[test]
fn message_never_stored() {
    let k = known;
    let h = hearing(&k);
    let heard = normalise(&read("Ilse said Bran gave Ilse the bread yesterday."), &h).expect("kept");
    // The claim keeps the narrow message: no source, no tense, no names, the header of a telling.
    let msg = heard.held.claim.message();
    assert_eq!(msg.act, mcl::Act::Assert);
    assert_eq!(msg.certainty, mcl::Certainty::Sure);
    assert_eq!(msg.source, Source::None);
    assert!(msg.names.is_empty());
    assert_eq!(msg.speaker, Ent::Speaker);
    assert_eq!(msg.addressee, Ent::Addressee);
    assert!(msg.nodes.iter().all(|n| !matches!(n, Node::Op { .. } | Node::En(Ent::Name(_)))));
}

#[test]
fn wide_hear_keeps_origin_trade_liking_and_need_scaled_by_listening() {
    let k = |name: &str| match name {
        "Mara" => Some(ILSE),
        _ => known(name),
    };
    let h = hearing(&k);
    let lines = [
        "I come from the coast.",
        "I am a carpenter.",
        "I like fish.",
        "I need an axe.",
        "Mara sells bread.",
        "Mara has two loaves.",
    ];
    for line in lines {
        let r = read(line);
        assert!(normalise(&r, &h).is_err(), "narrow hear must still refuse {line:?}");
        let hi = normalise_with(&r, &h, true, 80).unwrap_or_else(|e| panic!("{line:?} refused: {e:?}"));
        let lo = normalise_with(&r, &h, true, 40).unwrap_or_else(|e| panic!("{line:?} refused at 40: {e:?}"));
        assert!(hi.held.claim.is_wide(), "{line:?} should be a wide claim");
        assert_eq!(hi.held.teller, Some(SPEAKER));
        let base = pct(70);
        let want_hi = Unit(((base * (40 + 80 * 60 / 100)) / 100) as u16);
        let want_lo = Unit(((base * (40 + 40 * 60 / 100)) / 100) as u16);
        assert_eq!(hi.held.confidence, want_hi, "{line:?} at listening 80");
        assert_eq!(lo.held.confidence, want_lo, "{line:?} at listening 40");
        assert!(lo.held.confidence < hi.held.confidence, "{line:?}");
    }
}

/// `counter(1)` with every organic switch on and the host's request up: kill the boar for 13 coins.
pub(super) fn request_up() -> (Sim, Society, Board, Life, PersonId, PersonId) {
    let (sim, mut soc, mut board, mut life, host, player) = counter(1);
    life.set_organic(crate::features::Organic::all());
    assert!(sim.trouble().is_some(), "the boar is up");
    let mut sim = sim;
    let want = Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
    {
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.post_request(host, want, 13, 0, &mut cx);
    }
    (sim, soc, board, life, host, player)
}

pub(super) fn words(spoken: &[Spoken]) -> Vec<String> {
    spoken.iter().map(|s| s.utter.text.clone()).collect()
}

/// The same person weighs the same taker the same, said or taken from the menu: twin towns, one by each way.
pub(super) fn menu_answer(ask: u16) -> (crate::Answer, u16) {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.take_up(player, host, 1, ask, crate::Cause::None, &mut cx)
}

#[test]
fn a_line_of_taking_up_is_agreed_and_written() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 13 coins.");
    let t = life.request(1).and_then(|r| r.terms_of(player)).copied().unwrap_or_else(|| panic!("no terms: {:?}", words(&said)));
    assert_eq!((t.with, t.answer, t.reward), (host, crate::Answer::Agree, 13), "{:?}", words(&said));
    assert_eq!(menu_answer(13), (t.answer, t.reward), "the menu gives the same terms on a twin town");
    let text = words(&said).join(" ");
    assert!(text.contains("13 coins"), "{text}");
}

#[test]
fn a_counter_is_accepted_by_yes() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 40 coins.");
    let t = life.request(1).and_then(|r| r.terms_of(player)).copied().unwrap_or_else(|| panic!("no terms: {:?}", words(&said)));
    let (answer, reward) = (t.answer, t.reward);
    assert_eq!(answer, crate::Answer::Counter, "{:?}", words(&said));
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Yes.");
    let t = life.request(1).and_then(|r| r.terms_of(player)).copied().expect("terms");
    assert_eq!((t.answer, t.reward), (crate::Answer::Agree, reward));
}

#[test]
fn a_yes_after_another_question_accepts_nothing() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 40 coins.");
    assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.answer), Some(crate::Answer::Counter));
    // another question is asked and answered: the counter is no longer the last thing said
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "What is your name?");
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Yes.");
    assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.answer), Some(crate::Answer::Counter), "nothing was accepted");
}

#[test]
fn one_who_backs_nothing_takes_nothing_up() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    let other = PersonId((host.0 + 1) % 16);
    assert!(!life.request(1).expect("request").backs(other));
    // the player stands by another resident, who backs nothing
    let at = crate::speech::resident_stands(&sim)[other.index()];
    life.set_visitors(vec![Stand { who: player, ..at }], 0);
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, other, "I will kill the boar for 13 coins.");
    assert!(life.request(1).is_some_and(|r| r.terms.is_empty()), "nothing written");
}

#[test]
fn no_open_request_means_no_terms() {
    let (mut sim, mut soc, mut board, mut life, host, player) = counter(1);
    life.set_organic(crate::features::Organic::all());
    let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 13 coins.");
    assert!(life.requests().is_empty());
    assert!(!words(&said).join(" ").contains("pay"), "{:?}", words(&said));
}

#[test]
fn a_question_or_a_report_takes_up_nothing() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    for line in ["If I kill the boar, will you pay me?", "Tom said he will kill the boar.", "Will you kill the boar for 13 coins?"] {
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
        assert!(life.request(1).is_some_and(|r| r.terms.is_empty()), "{line}");
    }
}

#[test]
fn a_bond_noted_by_the_chat_is_written_at_the_tick() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    let before = soc.minds.relation(host, player);
    life.chat.note_bond(host, player, 0, 5, 7);
    pass(&mut sim, &mut soc, &mut board, &mut life, 2);
    let after = soc.minds.relation(host, player);
    assert_eq!((after.liking - before.liking, after.trust - before.trust), (5, 7));
}
