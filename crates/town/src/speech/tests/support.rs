use crate::test_tongue::tongue;
use super::*;

/// A promise of wood, kept or not, with the host's mind on: the host's state afterwards,
/// and the state of someone who was not in it, before and after.
pub(super) fn promise_run(keep: bool, mode: crate::minds::Mode, learner: mind::Learner) -> (mind::MindState, mind::MindState, mind::MindState, mind::MindState) {
    let mut f = Fix::new();
    let (host, visitor) = (f.host, f.visitor);
    let cfg = crate::minds::Config { mode, profile: mind::Profile::P64, learner, mask: mind::Mask::none(), net_max: 20, weights: None };
    f.life.set_minds(crate::minds::Minds::new(cfg, 7, f.sim.world().people.len()));
    let bystander = PersonId((host.0 + 1) % 16);
    if let Some(m) = f.life.minds.as_mut() {
        m.stir(host);
        m.stir(bystander);
    }
    let snap = |f: &Fix, who: PersonId| f.life.minds().and_then(|m| m.state(who).cloned()).unwrap_or_else(|| mind::MindState::new(&mind::Topology::build(mind::Profile::P64, 7), 7, mind::MindId(0)));
    let (host0, by0) = (snap(&f, host), snap(&f, bystander));
    let (_, s) = f.ask_host("I can bring wood tomorrow.");
    assert_eq!(only(s).plan.utt.act, Act::Thank);
    if keep {
        let world = f.sim.world();
        let l = f.life.living.as_mut().expect("living");
        let wood = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
        l.ledger.sell(world, &mut l.things, wood, 2, visitor, host, 0, 0).expect("a gift through the ledger");
    }
    f.later(3);
    f.later(6);
    (host0, snap(&f, host), by0, snap(&f, bystander))
}

// --- Organic speech, packet D1 (fixtures T08-T12) ---

pub(super) const LONG: &str = "Good morning to all of you, I have fresh bread and cheese here today";

/// A fixture in organic mode, with the speaker and three visitors standing outdoors far from the
/// townsfolk, at 2, 5 and 9 tiles from the speaker.
pub(super) fn organic_yard() -> (Fix, [PersonId; 3]) {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let base = f.visitor.0;
    let at = |i: u32, x: i32| Stand { who: PersonId(base + i), place: None, tile: Pos::new(-900 + x, -900) };
    f.life.set_visitors(vec![at(0, 0), at(1, 2), at(2, 5), at(3, 9)], 0);
    (f, [PersonId(base + 1), PersonId(base + 2), PersonId(base + 3)])
}

pub(super) fn heard_by(f: &Fix, who: PersonId) -> Vec<crate::organic::HeardSpeech> {
    f.life.chat().heard_log().iter().filter(|h| h.listener == who).cloned().collect()
}

// --- Packet F2b: the trade for grain, answered ------------------------------------------

/// An organic fixture where the visitor has twenty coins; the host keeps the inn's grain.
pub(super) fn grain_fix() -> Fix {
    use crate::ledger::Account;
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let visitor = f.visitor;
    let l = f.things();
    l.ledger.mint(Account::Person(visitor), 20, 0);
    f
}

pub(super) fn grain_of(f: &mut Fix, who: PersonId) -> u32 {
    if who != f.host {
        return f.stock_of(who, Kind::Grain);
    }
    let inn = f.inn;
    let l = f.things();
    l.things.ids().into_iter().filter_map(|i| l.things.get(i)).filter(|t| t.kind == Kind::Grain && t.owner == Owner::Place(inn)).map(|t| u32::from(t.qty)).sum()
}

/// Coins of a person; the host sells the inn's grain, so its coins are the inn's.
pub(super) fn coins_of(f: &mut Fix, who: PersonId) -> u32 {
    let acct = if who == f.host { crate::ledger::Account::Place(f.inn) } else { crate::ledger::Account::Person(who) };
    f.things().ledger.coins(acct)
}

pub(super) fn cost_of(s: &Spoken) -> Option<u32> {
    let c = s.plan.utt.content.as_ref()?;
    (s.plan.utt.act == Act::Assert && c.pred == Concept::Cost).then_some(c.coins?)
}

/// The host says the price of one measure of grain.
pub(super) fn quoted(f: &mut Fix) -> u32 {
    let (_, s) = f.ask_host("Do you have grain?");
    let have = only(s);
    let c = have.plan.utt.content.as_ref().expect("a have");
    let stock = grain_of(f, f.host);
    assert_eq!((c.pred, c.qty, c.neg), (Concept::Have, Some(stock), false));
    let (_, s) = f.ask_host("How much is it?");
    cost_of(&only(s)).expect("a price")
}

// ---- cultural variants (K1b) ----

/// A chat in organic mode with variants on, two awake residents near the visitor's stand and a
/// third far away, and the stands of all.
pub(super) fn variant_chat(f: &mut Fix) -> (Chat, [PersonId; 3], Stand, Vec<Stand>) {
    f.sim.advance(2 * 3600);
    let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
        .map(PersonId)
        .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
        .collect();
    let (a, b, far) = (awake[0], awake[1], awake[2]);
    let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
        .map(|i| Stand { who: PersonId(i), place: None, tile: Pos::new(80 + i as i32 * 20, 80) })
        .collect();
    stands[a.index()].tile = Pos::new(11, 10);
    stands[b.index()].tile = Pos::new(12, 10);
    let me = Stand { who: f.visitor, place: None, tile: Pos::new(10, 10) };
    stands.push(me);
    let all: Vec<Concept> = Concept::ALL.to_vec();
    let mut chat = Chat::new();
    chat.set_mode(SpeechMode::Organic);
    chat.set_variants(Variants::new(7, &[0; 16]));
    for who in [a, b, far] {
        chat.set_vocab(who, &all, &all);
    }
    (chat, [a, b, far], me, stands)
}

pub(super) fn gv(id: u8) -> Variant {
    Variant { domain: Domain::Greeting, id }
}

// --- Packet U10: a greeting said to the air is answered by those it reaches, each deciding alone ---

/// Lets the town run until `n` or more residents stand within the floor's reach of one another in
/// one place, and puts the visitor on that spot. Returns the residents near, nearest first.
pub(super) fn crowd_at(f: &mut Fix, n: usize, idle: bool) -> Vec<PersonId> {
    for _ in 0..(3 * 24 * 60) {
        f.sim.advance(60);
        let stands = resident_stands(&f.sim);
        let awake = |p: PersonId| {
            let a = f.sim.bodies()[p.index()].activity;
            a != world::Activity::Sleep && !(idle && a == world::Activity::Work)
        };
        for a in &stands {
            let near: Vec<&Stand> = stands.iter().filter(|b| b.who != a.who && b.place == a.place && crate::floor::close(a, b) && awake(b.who)).collect();
            if awake(a.who) && near.len() + 1 >= n {
                f.life.set_visitors(vec![Stand { who: f.visitor, place: a.place, tile: a.tile }], 0);
                let mut who: Vec<PersonId> = near.iter().map(|b| b.who).collect();
                who.push(a.who);
                return who;
            }
        }
    }
    panic!("no crowd of {n} in three days");
}

pub(super) fn answers(f: &mut Fix, text: &str) -> Vec<Spoken> {
    f.life.set_speech_mode(SpeechMode::Organic);
    f.say(text, Volume::Say, None);
    f.wait(40).into_iter().filter(|s| s.utter.to == Some(f.visitor)).collect()
}

// --- Packets 1S4 to 1S9: the town's part of the chat's quick fixes ---

/// The visitor at the keeper's counter: two tiles from the keeper, in the inn, organic speech.
pub(super) fn at_the_counter(seed: u64) -> Fix {
    let mut f = Fix::seeded(seed);
    f.life.set_speech_mode(SpeechMode::Organic);
    let at = f.host_stand();
    f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    f
}

pub(crate) fn with_counter_ground(run: impl FnOnce(&Chat, PersonId, &Ground<'_>)) {
    let f = at_the_counter(1);
    let ground = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(),
        stands: Vec::new(), quote: None, requests: &[] };
    run(f.life.chat(), f.host, &ground);
}

pub(super) fn open_say(f: &mut Fix, text: &str) -> Vec<Spoken> {
    f.say(text, Volume::Say, None);
    let to = f.visitor;
    f.wait(14).into_iter().filter(|s| s.utter.to == Some(to)).collect()
}

/// A line said to the host in organic speech, and what the host answers within the wait.
pub(super) fn tell_host(f: &mut Fix, text: &str) -> Vec<Spoken> {
    let to = Some(f.host);
    f.say(text, Volume::Say, to);
    let visitor = f.visitor;
    f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor)).collect()
}

pub(super) const TRADE_SEVEN: [&str; 7] = [
    "Do you have any bread?",
    "How much is a loaf of bread?",
    "That's too expensive.",
    "Could you sell it to me for three coins?",
    "Can I pay you tomorrow?",
    "How much would you give me for a hide?",
    "Here you are.",
];

/// Two idle residents near one another in the open, away from any workplace of theirs, with the
/// visitor standing one step in front of the first one.
pub(super) fn open_pair(seed: u64) -> Option<(Fix, PersonId, PersonId)> {
    let mut f = Fix::seeded(seed);
    f.life.set_speech_mode(SpeechMode::Organic);
    let crowd = crowd_at(&mut f, 2, true);
    let stands = resident_stands(&f.sim);
    let (a, b) = (stands[crowd[0].index()], stands[crowd[1].index()]);
    let world = f.sim.world();
    if [a, b].iter().any(|s| s.place.is_some_and(|p| world.people[s.who.index()].work == p)) {
        return None;
    }
    let (dx, dy) = match f.sim.bodies()[a.who.index()].facing {
        sim::Facing::Right => (1, 0),
        sim::Facing::Left => (-1, 0),
        sim::Facing::Down => (0, 1),
        sim::Facing::Up => (0, -1),
    };
    f.life.set_visitors(vec![Stand { who: f.visitor, place: a.place, tile: Pos::new(a.tile.x + dx, a.tile.y + dy) }], 0);
    Some((f, a.who, b.who))
}

// --- Packet 3S8c: what is heard is kept (lingua.md 13.7) ---

/// A resident the host has met, and the first name by which the reader reads them.
pub(super) fn met_pair(f: &mut Fix) -> (PersonId, String) {
    let other = PersonId((f.host.0 + 1) % f.sim.world().people.len() as u32);
    f.soc.minds.adjust(f.host, other, 60, 0, 0);
    let first = f.sim.world().people[other.index()].name.split_whitespace().next().unwrap().to_string();
    (other, first)
}

/// A line said to `to` by `who`, whether a resident or the visitor; the delivery of each listener.
pub(super) fn say_from(f: &mut Fix, who: PersonId, text: &str, volume: Volume, to: Option<PersonId>) -> Vec<Delivery> {
    let id = f.life.chat.fresh_id();
    let from = if who == f.visitor { f.visitor_stand() } else { speech_stand(&f.sim, who) };
    let u = Utter { id, speaker: who, from, text: text.to_string(), volume, to };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.say(u, &mut cx)
}

// --- Relations and feelings shape speech (packets 2S2, 2S3) ---

/// The host as the asker's enemy: the visitor has been insulted and attacked by... the other
/// way round, the host was insulted and attacked by the visitor, `times` times.
pub(super) fn feud(f: &mut Fix, times: u32) {
    let (host, visitor) = (f.host, f.visitor);
    let mut t = f.sim.tension(host);
    for _ in 0..times {
        t = f.soc.feel_social(host, overmind::affect::Social::Insult, Some(visitor), Unit::from_percent(80), t);
        t = f.soc.feel_social(host, overmind::affect::Social::Attack, Some(visitor), Unit::from_percent(80), t);
    }
    f.sim.set_tension(host, t);
    cool_down(f);
}

/// A day passes for the host's feelings and tension: anger and fear are gone, the grudge is not.
pub(super) fn cool_down(f: &mut Fix) {
    f.soc.recover_feelings(f.host, 24 * 60);
    f.sim.set_tension(f.host, world::Tension::ZERO);
}

/// The host as the asker's friend: gifts and help, `times` times.
pub(super) fn friendship(f: &mut Fix, times: u32) {
    let (host, visitor) = (f.host, f.visitor);
    let mut t = f.sim.tension(host);
    for _ in 0..times {
        t = f.soc.feel_social(host, overmind::affect::Social::Gift, Some(visitor), Unit::from_percent(80), t);
        t = f.soc.feel_social(host, overmind::affect::Social::Help, Some(visitor), Unit::from_percent(80), t);
    }
    f.sim.set_tension(host, t);
}

pub(super) fn willing_of(f: &Fix) -> u8 {
    let stands = resident_stands(&f.sim);
    let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands, quote: None, requests: &[] };
    reply::willing_toward(f.host, f.visitor, &g)
}

/// The switches of the chart reader and of the intentions, with the repair that asks about a line.
pub(super) fn grammar_on() -> crate::features::Organic {
    crate::features::Organic { native_vocab: true, focus: true, repair: true, ladder: true, grammar: true, intent: true, ..Default::default() }
}

/// Word choice and disclosure depend on focus and trust. Compare the listener's
/// meaning with that of the complete line in exactly the same conversation.
pub(super) fn heard_as(f: &mut Fix, fragment: &str, whole: &str) -> String {
    f.life.chat.set_lab(true);
    let answer = asked(f, fragment);
    let trace = f.life.chat.take_lab().into_iter()
        .find(|r| r.listener == f.host && r.text == fragment).unwrap();
    let direct = tongue().analyze(whole, &trace.cx);
    let message = |a: &Analysis| tongue().heard(a.readings.first().unwrap()).0.spell();
    assert_eq!(message(&trace.analysis), message(&direct), "{fragment} should mean {whole}");
    answer
}

pub(super) fn memory_on() -> crate::features::Organic {
    crate::features::Organic { native_vocab: true, focus: true, memory: true, ..Default::default() }
}

/// The three lines of a sale at the counter: asked, priced, taken.
pub(super) fn buy_bread(f: &mut Fix) {
    for line in ["Do you have bread?", "How much is it?", "I will take it."] {
        let _ = tell_host(f, line);
    }
}

pub(super) fn texts(spoken: Vec<Spoken>) -> Vec<String> {
    spoken.into_iter().map(|s| s.utter.text).collect()
}

/// The visitor asks the host a line; what the host says back, whole.
pub(super) fn asked(f: &mut Fix, line: &str) -> String {
    texts(tell_host(f, line)).join(" | ")
}

pub(super) fn conversation_on() -> crate::features::Organic {
    crate::features::Organic { memory: true, listening: true, ..grammar_on() }
}

/// A gift of meat as `apply` leaves it: a `Queued` receipt and the order for the game.
pub(super) fn queue_meat(chat: &mut Chat, line: u64) -> OrderId {
    let (giver, taker) = (PersonId(7), PersonId(3));
    let id = (line, taker.0, giver.0);
    chat.receipts.insert(id, DeedTrace { trigger: line, actor: taker, addressee: giver, deed: Deed::TakeMeat,
        outcome: DeedOutcome::Queued, why: None, understood: Some(true) });
    chat.meat.push(MeatOrder { id, giver, taker });
    id
}

/// Terms of a request as `apply` leaves them: a `Queued` receipt and the order in `taken_up`.
pub(super) fn queue_terms(chat: &mut Chat, line: u64, deed: Deed) -> OrderId {
    let (asker, me) = (PersonId(7), PersonId(3));
    let id = (line, me.0, asker.0);
    chat.receipts.insert(id, DeedTrace { trigger: line, actor: me, addressee: asker, deed: deed.clone(),
        outcome: DeedOutcome::Queued, why: None, understood: Some(true) });
    chat.taken_up.push((id, asker, me, deed));
    id
}

/// What the resident owes the other after a deed was rejected: one honest line, and none after an applied one.
pub(super) fn owed(chat: &Chat, me: u32, to: u32) -> Vec<(crate::turns::Kind, String)> {
    chat.turns.items().iter().filter(|i| i.me.0 == me && i.to.0 == to).map(|i| (i.kind, i.text.clone())).collect()
}

pub(super) struct DecliningLanguage;

impl lingua::plan::LanguagePort for DecliningLanguage {
    fn read(&self, _: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
        lingua::plan::Readings::default()
    }

    fn word(&self, _: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner)
        -> Option<lingua::plan::Wording> { None }
}

pub(super) fn concern(f: &Fix, other: PersonId, text: &str, now: GameTime) -> (bool, u8, u8) {
    let g = Ground {
        sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects,
        stands: vec![f.host_stand(), f.visitor_stand()], quote: None, requests: &[],
    };
    let a = tongue().analyze(text, &LanguageContext::everything());
    let msg = tongue().heard(&a.readings[0]).0;
    msg.validate().unwrap();
    let turn = crate::listening::ListenTurn {
        listener: f.host, speaker: other, prev: None, addressed: true, streak: 1,
        msg: Some(&msg), profile_reads: true, has_unknown: false, g: &g,
    };
    let s = f.life.chat.stakes(&turn, now);
    let level = crate::listening::selective(&turn, &[], None, now, s);
    (s.unfinished, s.emotional, level)
}

/// The visitor in the host's place, a fresh day on: the clock is moved a day and the visitor put by the host again.
pub(super) fn next_day(f: &mut Fix) -> (u32, Option<kernel::PlaceId>) {
    f.sim.advance(86_400);
    let _ = f.wait(1);
    let at = f.host_stand();
    f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    (f.sim.now().day() as u32, at.place)
}

pub(super) fn host_profile(f: &Fix) -> crate::memory::Profile {
    crate::memory::Profile::of(&f.sim.world().people[f.host.index()])
}

pub(super) fn when(day: u32, minute: u16) -> crate::memory::When {
    crate::memory::When { day, minute }
}
