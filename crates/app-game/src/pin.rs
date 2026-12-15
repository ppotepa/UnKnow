//! Pins of what `app-game` does today (step 3G1p of docs/lingua.md 13.5): scenes staged as the
//! tests of `stage6d`, `stage6e`, `live_tests`, `side/composer`, `group_conversation`, `wild`,
//! `room` and `ending` stage them, re-run with the chronicle on for seeds 1 to 3, and what each
//! leaves behind: the state hash, the chronicle, the chat's lines, the book's three pages, the
//! chat's rows, the composer's menus, what was overheard and how loud each deed is.
//!
//! The recorded files are `golden/app-game-pin-{lines,book,hearing,menus}.txt`. Seed 1 is
//! recorded as whole text; the other seeds by one line with a Hash64 of the whole text of each
//! part, so any change still fails. Re-recording is the coordinator's act (UPDATE_GOLDEN=1) and
//! is not part of any step that moves code.

use know::claim::Claim;
use know::fx::FrameForms;
use crate::bubbles::{band_for, Band, Talk};
use crate::converse::{Pick, Stage, GROUPS};
use crate::game::Game;
use crate::journal::Journal;
use kernel::{Hash64, PersonId, Unit};
use platform::Key;
use std::collections::BTreeMap;
use std::fmt::Write;
use talk::{Act, Tone};
use world::items::Item;
use know::fx::Belief;
use world::{Evidence, Frame, Mode, Params, PlaceKind, Pos, Ref, Role, Verb};

/// The four recorded texts.
#[derive(Default)]
struct Pins {
    lines: String,
    book: String,
    hearing: String,
    menus: String,
}

fn digest(text: &str) -> String {
    let mut h = Hash64::new();
    h.u32(text.len() as u32).bytes(text.as_bytes());
    format!("{:016x}", h.finish())
}

/// A part of a text: whole when `whole`, else one line with its digest and its count of lines.
fn put(out: &mut String, whole: bool, label: &str, body: &str) {
    if whole {
        let _ = writeln!(out, "== {label}");
        for l in body.lines() {
            let _ = writeln!(out, "{l}");
        }
    } else {
        let _ = writeln!(out, "== {label} hash={} lines={}", digest(body), body.lines().count());
    }
}

fn params(seed: u64) -> Params {
    Params { seed, size: 44, people: 16, scenario: world::Scenario::Town }
}

/// The demo town at noon, with a chronicle kept.
fn noon(seed: u64) -> Game {
    let mut g = Game::start(&params(seed), 32, Journal::on("test"));
    g.sim.advance(6 * 3600);
    g.prejot();
    g
}

fn stand(g: &mut Game, at: Pos) {
    g.x = at.x * g.tile + g.tile / 2;
    g.y = at.y * g.tile + g.tile * 3 / 4;
    g.sim.set_player(at);
}

fn outdoors(g: &Game) -> Vec<PersonId> {
    (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside.is_none() && !g.sim.world().in_wild(g.tile_of(*p))).collect()
}

fn pair(g: &Game) -> Option<(PersonId, PersonId)> {
    let out = outdoors(g);
    out.iter().flat_map(|&a| out.iter().map(move |&b| (a, b))).find(|&(a, b)| a != b && g.tile_of(a).steps_to(g.tile_of(b)) <= 3)
}

fn belief(g: &Game, claim: Frame, how: Evidence, percent: u32) -> Belief {
    Belief { claim, confidence: Unit::from_percent(percent as u8), evidence: how, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 }
}

/// A fresh deed that `a` holds and `b` does not.
fn news(g: &mut Game, a: PersonId, b: PersonId) -> Option<Frame> {
    let victim = outdoors(g).into_iter().find(|&p| p != a && p != b)?;
    let frame = *town::attack_claim(&g.sim, world::beast::BOAR, victim, g.tile_of(a), g.sim.now().day() as u32).view();
    let b = belief(g, frame, Evidence::Witnessed, 90);
    g.soc.minds.learn(a, b);
    Some(frame)
}

fn spell(g: &Game, f: &Frame) -> String {
    overmind::spell_frame(f, &g.log_names())
}

fn spell_opt(g: &Game, f: &Option<Frame>) -> String {
    f.as_ref().map_or("-".to_string(), |f| spell(g, f))
}

/// A stored claim spelled by its view, as the frame it replaced was.
fn spell_claim_opt(g: &Game, c: &Option<know::claim::Claim>) -> String {
    spell_opt(g, &c.as_ref().map(|c| *c.view()))
}

/// The recorded word for a pick (`Pick` has no `Debug` of its own).
fn pick_str(g: &Game, p: &Pick) -> String {
    match p {
        Pick::Group(i) => format!("Group({i})"),
        Pick::Act(a) => format!("Act({a:?})"),
        Pick::Topic(t) => format!("Topic({})", spell_claim_opt(g, t)),
        Pick::Tone(t) => format!("Tone({t:?})"),
        Pick::Close => "Close".into(),
        Pick::Ware(t, sell) => format!("Ware({t:?},{sell})"),
        Pick::Bid(n, haggle) => format!("Bid({n},{haggle})"),
        Pick::Nothing => "Nothing".into(),
        Pick::Town => "Town".into(),
        Pick::Request(id) => format!("Request({id})"),
        Pick::TakeUp(n) => format!("TakeUp({n})"),
        Pick::Accept => "Accept".into(),
        Pick::Listen => "Listen".into(),
        Pick::JoinGroup => "JoinGroup".into(),
        Pick::GroupTarget(p) => format!("GroupTarget({p:?})"),
        Pick::GroupClaim(f) => format!("GroupClaim({})", spell(g, f.view())),
        Pick::SharePrivate => "SharePrivate".into(),
        Pick::SharePublic => "SharePublic".into(),
        Pick::LeaveGroup => "LeaveGroup".into(),
    }
}

fn menu_text(g: &Game) -> String {
    g.menu().iter().map(|i| format!("{} -> {}\n", i.label, pick_str(g, &i.pick))).collect()
}

/// The composer's menu at every stage, and at the stage of topics for every act.
fn sweep(g: &mut Game) -> String {
    let mut s = String::new();
    let Some(c) = g.conv.as_ref() else { return "no talk\n".into() };
    let (stage, group, act) = (c.stage, c.group, c.act);
    let stages = [Stage::Group, Stage::Act, Stage::Topic, Stage::Tone, Stage::Over, Stage::Wares, Stage::Bid, Stage::Terms];
    for stage in stages {
        for group in 0..GROUPS.len() {
            if matches!(stage, Stage::Act) || group == 0 {
                let c = g.conv.as_mut().unwrap();
                (c.stage, c.group) = (stage, group);
                let _ = writeln!(s, "-- stage {stage:?} group {group}");
                s.push_str(&menu_text(g));
            }
        }
    }
    for a in GROUPS.iter().flat_map(|g| g.1.iter().copied()).chain([Act::Insist, Act::Greet, Act::Confirm]) {
        let c = g.conv.as_mut().unwrap();
        (c.stage, c.act) = (Stage::Topic, a);
        let _ = writeln!(s, "-- topics of {a:?}");
        s.push_str(&menu_text(g));
    }
    let c = g.conv.as_mut().unwrap();
    (c.stage, c.group, c.act) = (stage, group, act);
    s
}

/// The chronicle: the first 60 lines whole when `whole`, the rest by a digest, and the count of
/// lines per kind; when not whole, one digest of every line.
fn chronicle_part(out: &mut String, whole: bool, label: &str, g: &Game) {
    let all = g.journal.lines_from(0);
    let mut kinds: BTreeMap<String, u32> = BTreeMap::new();
    for l in all {
        let k = chronicle::parse(l).map_or("?".to_string(), |e| format!("{:?}", e.kind));
        *kinds.entry(k).or_default() += 1;
    }
    let counts: String = kinds.iter().map(|(k, n)| format!("{k}={n} ")).collect();
    let text: String = all.iter().map(|l| format!("{}\n", l.trim_end_matches('\n'))).collect();
    if whole {
        let head: String = text.lines().take(60).map(|l| format!("{l}\n")).collect();
        let rest: String = text.lines().skip(60).map(|l| format!("{l}\n")).collect();
        put(out, true, &format!("{label} chronicle first 60"), &head);
        put(out, false, &format!("{label} chronicle rest"), &rest);
    } else {
        put(out, false, &format!("{label} chronicle"), &text);
    }
    let _ = writeln!(out, "== {label} chronicle lines={} kinds: {counts}", all.len());
}

fn chat_lines(g: &Game) -> String {
    g.lines
        .today()
        .iter()
        .map(|l| format!("{}:{} {:?} {:?} {:?} {:?} claim={}\n", l.day, l.second, l.thread, l.source, l.speaker, l.text, spell_claim_opt(g, &l.claim)))
        .collect()
}

fn page(entries: &[crate::book::Entry]) -> String {
    entries.iter().map(|e| e.lines.iter().map(|(t, c)| format!("{t} |{c}\n")).collect::<String>() + "--\n").collect()
}

fn chat_rows(g: &Game) -> String {
    let chat = crate::side::chat::model(g);
    let mut s = String::new();
    for t in chat.threads() {
        let _ = writeln!(s, "thread {:?} {:?} unread={}", t.id, t.title, t.unread);
        for l in &t.lines {
            let _ = writeln!(s, "  {}:{} {:?} {:?} {:?} entry={:?}", l.day, l.minute, l.speaker, l.source, l.text, l.entry);
        }
    }
    s
}

fn hearing_text(g: &Game, told: &[Frame]) -> String {
    let mut s = String::new();
    for t in &g.hearing.talks {
        let _ = writeln!(
            s,
            "talk {:?}>{:?} {} {:?} born={} until={} began={} mark={} caught={:?} event={:?}",
            t.speaker, t.other, spell(g, t.claim.view()), t.sentence, t.born, t.until, t.began.0, t.mark, t.caught, t.event
        );
    }
    for o in &g.hearing.heard {
        let _ = writeln!(s, "heard {} from={:?} mark={} band={:?}", spell(g, o.claim.view()), o.from, o.mark, g.hearing.talks.iter().find(|t| t.mark == o.mark).map(|t| t.caught));
    }
    // `Hearing::of` over 30 frames: the told ones, and made ones.
    let mut frames: Vec<Frame> = told.to_vec();
    frames.extend(g.hearing.heard.iter().map(|o| *o.claim.view()));
    for i in 0..30u32 {
        let verb = Verb::ALL[i as usize % 20];
        let f = Frame::new(verb).agent(Ref::Person(PersonId(i % 5))).patient(if i % 3 == 0 { Ref::Someone } else { Ref::Person(PersonId(i % 7)) });
        frames.push(f);
    }
    for f in frames.iter().take(30 + told.len()) {
        let _ = writeln!(s, "of {} = {:?}", spell(g, f), g.hearing.of_claim(&overmind::claim_of(f)));
    }
    s
}

/// Everything one scene leaves behind goes into the four texts.
fn observe(p: &mut Pins, label: &str, g: &mut Game, whole: bool, extra: &str, told: &[Frame]) {
    let _ = writeln!(p.lines, "# {label} hash={:016x}", g.hash());
    if !extra.is_empty() {
        put(&mut p.lines, whole, &format!("{label} script"), extra);
    }
    chronicle_part(&mut p.lines, whole, label, g);
    put(&mut p.lines, whole, &format!("{label} chat lines"), &chat_lines(g));
    put(&mut p.book, whole, &format!("{label} journal page"), &page(&g.journal_entries(560)));
    put(&mut p.book, whole, &format!("{label} people page"), &page(&g.people_entries(560)));
    put(&mut p.book, whole, &format!("{label} request page"), &page(&g.request_entries(560)));
    put(&mut p.book, whole, &format!("{label} chat rows"), &chat_rows(g));
    put(&mut p.hearing, whole, &format!("{label} hearing"), &hearing_text(g, told));
    let people: Vec<PersonId> = g.known_people();
    let menu = format!("known {people:?}\n{}", menu_text(g));
    put(&mut p.menus, whole, &format!("{label} menu now"), &menu);
}

// ---- the scenes ----

/// A talk in which the player tells, gossips, warns and asks.
fn scene_talk(p: &mut Pins, seed: u64, whole: bool) {
    let mut g = noon(seed);
    let mut script = String::new();
    let Some((a, b)) = pair(&g) else { return observe(p, &format!("talk s{seed}"), &mut g, whole, "no pair", &[]) };
    let held = news(&mut g, a, b);
    let other = outdoors(&g).into_iter().find(|&q| q != a && q != b).unwrap();
    let me = g.player;
    let claim = held.unwrap_or_else(|| Frame::new(Verb::Attack).agent(Ref::Person(other)).patient(Ref::Someone));
    let bel = belief(&g, claim, Evidence::Witnessed, 90);
    g.soc.minds.learn(me, bel);
    let feeling = world::social::asks_feeling(a, other);
    let (x, y) = g.feet(a);
    (g.x, g.y) = (x, y);
    g.known.introduce(other, crate::known::How::Greeted, 0);
    g.begin_talk(a);
    let moves: [(Act, Tone, Option<Frame>); 8] = [
        (Act::Tell, Tone::Plain, Some(claim)),
        (Act::Gossip, Tone::Warm, Some(claim)),
        (Act::Warn, Tone::Firm, Some(claim)),
        (Act::Ask, Tone::Plain, None),
        (Act::Ask, Tone::Sly, Some(feeling)),
        (Act::Ask, Tone::Plain, Some(claim)),
        (Act::Tell, Tone::Warm, Some(g.hunt_claim())),
        (Act::TakeLeave, Tone::Plain, None),
    ];
    for (act, tone, topic) in moves {
        let ok = g.make_move(act, tone, topic);
        let c = g.conv.as_ref();
        let _ = writeln!(
            script,
            "{act:?} {tone:?} topic={} ok={ok} said={:?} line={:?} reply={:?} overheard={:?}",
            spell_opt(&g, &topic),
            c.map(|c| c.said.clone()),
            c.map(|c| c.line.clone()),
            c.map(|c| c.reply),
            c.map(|c| c.overheard.clone())
        );
    }
    observe(p, &format!("talk s{seed}"), &mut g, whole, &script, &[claim]);
}

/// The composer's menus at every stage and for every act, in a talk with something to tell.
fn scene_menus(p: &mut Pins, seed: u64, whole: bool) {
    let mut g = noon(seed);
    let who = outdoors(&g)[0];
    let others: Vec<PersonId> = outdoors(&g).into_iter().filter(|&q| q != who).take(3).collect();
    for (k, &o) in others.iter().enumerate() {
        g.known.introduce(o, crate::known::How::Greeted, 0);
        let f = Frame::new(Verb::Attack).agent(Ref::Person(o)).patient(Ref::Person(who));
        let b = belief(&g, f, Evidence::Witnessed, 60 + 10 * k as u32);
        g.soc.minds.learn(g.player, b);
        let f = Frame::new(Verb::Give).agent(Ref::Person(o)).patient(Ref::Someone);
        let b = belief(&g, f, Evidence::Told, 70);
        g.soc.minds.learn(g.player, b);
    }
    let (x, y) = g.feet(who);
    (g.x, g.y) = (x, y);
    g.begin_talk(who);
    let label = format!("menus s{seed}");
    let s = sweep(&mut g);
    put(&mut p.menus, whole, &format!("{label} sweep"), &s);
    observe(p, &label, &mut g, whole, "", &[]);
}

fn tap(g: &mut Game, key: Key) {
    g.key(key, true);
    g.key(key, false);
}

/// The group conversation: listen, join, address, share, leave.
fn scene_group(p: &mut Pins, seed: u64, whole: bool) {
    let mut g = Game::start(&params(seed), 32, Journal::on("test"));
    g.life.enable_group_conversations();
    g.catch_up_town(6 * 3600 + 70 * 60);
    g.prejot();
    g.place_player("board");
    let label = format!("group s{seed}");
    let mut script = String::new();
    let Some((id, members)) = g.group_conversation_here() else {
        return observe(p, &label, &mut g, whole, "no group in earshot", &[]);
    };
    let _ = writeln!(script, "group {id} members {members:?}");
    let claim = g.hunt_claim();
    let b = belief(&g, claim, Evidence::Own, 100);
    g.soc.minds.learn(g.player, b);
    let step = |g: &mut Game, script: &mut String, what: &str| {
        let _ = writeln!(script, "{what}: conv={:?} listening={:?} now={} said={:?}", g.conv.as_ref().map(|c| (c.stage, c.group_id, c.group_target)), g.listening_group, g.sim.now().0, g.conv.as_ref().map(|c| c.said.clone()));
    };
    if let Some(target) = g.target() {
        tap(&mut g, Key::Confirm);
        if let Some(listen) = g.offers(target).iter().position(|o| *o == crate::game::Offer::Listen) {
            for _ in 0..listen {
                tap(&mut g, Key::Down);
            }
            tap(&mut g, Key::Confirm);
            step(&mut g, &mut script, "listen offered");
            tap(&mut g, Key::Confirm);
            step(&mut g, &mut script, "listening");
            g.step();
            tap(&mut g, Key::Confirm);
            if let Some(target) = g.offer.as_ref().map(|o| o.target) {
                if let Some(listen) = g.offers(target).iter().position(|o| *o == crate::game::Offer::Listen) {
                    for _ in 0..listen {
                        tap(&mut g, Key::Down);
                    }
                    tap(&mut g, Key::Confirm);
                }
            }
            step(&mut g, &mut script, "group panel");
            let _ = writeln!(script, "{}", menu_text(&g));
            tap(&mut g, Key::Down);
            tap(&mut g, Key::Confirm);
            step(&mut g, &mut script, "joined");
            let _ = writeln!(script, "{}", menu_text(&g));
            tap(&mut g, Key::Down);
            tap(&mut g, Key::Confirm);
            tap(&mut g, Key::Confirm);
            step(&mut g, &mut script, "addressed");
            let rows = g.menu();
            let _ = writeln!(script, "{}", menu_text(&g));
            if let Some(row) = rows.iter().position(|r| matches!(&r.pick, Pick::GroupClaim(f) if *f.view() == claim)) {
                for _ in 0..row {
                    tap(&mut g, Key::Down);
                }
                tap(&mut g, Key::Confirm);
                tap(&mut g, Key::Confirm);
                step(&mut g, &mut script, "shared");
                let _ = writeln!(script, "{}", menu_text(&g));
            }
            tap(&mut g, Key::Cancel);
            step(&mut g, &mut script, "left");
        }
    }
    for _ in 0..60 {
        g.step();
    }
    let _ = writeln!(script, "group lines: {:?}", g.group_lines.iter().map(|l| (l.id, l.from, l.to, spell(&g, l.claim.view()), l.private, l.text.clone())).collect::<Vec<_>>());
    observe(p, &label, &mut g, whole, &script, &[claim]);
}

/// A board entry read, with a note that names a person.
fn scene_board(p: &mut Pins, seed: u64, whole: bool) {
    let mut g = noon(seed);
    let mut script = String::new();
    let n = g.board.notes.len();
    let _ = writeln!(script, "notes {n}");
    let a = PersonId(0);
    let claim = Frame::new(Verb::Attack).agent(Ref::Person(a)).patient(Ref::Someone);
    g.board.notes.push(town::Note {
        id: u32::MAX,
        section: town::Section::News,
        source: town::Source::Warning(0),
        claim: Some(Claim::from_frame(&claim)),
        text: "A warning from the town.".into(),
        read: false,
        author: Some(PersonId(1)),
        backers: vec![PersonId(2)],
        reward: 0,
        day: 60,
    });
    for i in (0..g.board.notes.len()).rev() {
        g.read_note(i);
        let _ = writeln!(script, "read {i}: toast={:?} known={:?}", g.toast.as_ref().map(|t| t.0.clone()), g.known_people());
    }
    observe(p, &format!("board s{seed}"), &mut g, whole, &script, &[claim]);
}

/// A boar killed and carried home; meat given to a person and to the store.
fn scene_boar(p: &mut Pins, seed: u64, whole: bool) {
    let mut g = noon(seed);
    let mut script = String::new();
    let me = g.player.index();
    g.soc.goods[me].add(Item::Spear, 1);
    g.soc.goods[me].wielded = Some(Item::Spear);
    let mut strikes = 0;
    if !g.beasts.is_empty() {
        for _ in 0..60 {
            let b = g.beasts[0];
            if !b.alive {
                break;
            }
            stand(&mut g, b.at);
            g.strike(0);
            strikes += 1;
            if g.soc.health[me] < 30 {
                g.soc.health[me] = 80;
            }
        }
    }
    let _ = writeln!(script, "strikes={strikes} alive={:?} toast={:?} carrying={}", g.beasts.first().map(|b| b.alive), g.toast.as_ref().map(|t| t.0.clone()), g.carrying.is_some());
    let people = outdoors(&g);
    if let Some(&who) = people.first() {
        let at = g.tile_of(who);
        stand(&mut g, at);
        g.carry_home();
        let _ = writeln!(script, "carried: {}", g.carrying.is_some());
        g.soc.goods[me].add(Item::Meat, 4);
        let given = g.give_meat(who);
        let _ = writeln!(script, "give_meat {who:?} -> {given} toast={:?}", g.toast.as_ref().map(|t| t.0.clone()));
        let store = g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).map(|p| p.id);
        if let Some(store) = store {
            let at = g.sim.world().place(store).entry;
            stand(&mut g, at);
            let stores = g.sim.stores();
            let stored = g.store_meat(store);
            let _ = writeln!(script, "store_meat {store:?} -> {stored} stores {stores}>{}", g.sim.stores());
        }
    }
    for _ in 0..30 {
        g.step();
    }
    let hunt = g.hunt_claim();
    observe(p, &format!("boar s{seed}"), &mut g, whole, &script, &[hunt]);
}

/// An uninvited entry into an occupied home at night.
fn scene_uninvited(p: &mut Pins, seed: u64, whole: bool) {
    let mut g = Game::start(&params(seed), 32, Journal::on("test"));
    g.sim.advance(16 * 3600);
    g.prejot();
    let mut script = String::new();
    let home = g.sim.world().places.iter().filter(|p| p.kind == PlaceKind::Home).map(|p| p.id).find(|&h| !g.inside(h).is_empty());
    if let Some(home) = home {
        let inside = g.inside(home);
        let entry = g.sim.world().place(home).entry;
        g.place_player(&format!("{},{}", entry.x, entry.y + 1));
        let _ = writeln!(script, "home {home:?} inside {inside:?} invited={} target={:?}", g.invited(home), g.target());
        g.enter(home);
        let _ = writeln!(script, "toast={:?}", g.toast.as_ref().map(|t| t.0.clone()));
        for &q in &inside {
            let _ = writeln!(script, "{q:?} trust={} liking={}", g.soc.minds.relation(q, g.player).trust, g.soc.minds.relation(q, g.player).liking);
        }
    }
    for _ in 0..30 {
        g.step();
    }
    observe(p, &format!("uninvited s{seed}"), &mut g, whole, &script, &[]);
}

/// The player falls and wakes at the tavern.
fn scene_tavern(p: &mut Pins, seed: u64, whole: bool) {
    let mut g = noon(seed);
    g.soc.goods[g.player.index()].coins = 40;
    g.fall();
    let script = format!("toast={:?} coins={} health={} room={:?}\n", g.toast.as_ref().map(|t| t.0.clone()), g.soc.goods[g.player.index()].coins, g.soc.health[g.player.index()], g.room_place());
    for _ in 0..30 {
        g.step();
    }
    observe(p, &format!("tavern s{seed}"), &mut g, whole, &script, &[]);
}

/// A neighbour's approach in the winter demo, accepted or refused.
fn scene_neighbour(p: &mut Pins, seed: u64, yes: bool, whole: bool) {
    let args: Vec<String> = ["--seed", &seed.to_string(), "--demo", "evening"].iter().map(|s| s.to_string()).collect();
    let mut g = crate::session(&crate::parse_options(&args), true);
    let label = format!("neighbour {} s{seed}", if yes { "accepted" } else { "refused" });
    let mut script = String::new();
    let Some(who) = g.nearest() else { return observe(p, &label, &mut g, whole, "nobody near", &[]) };
    let now = g.sim.now();
    let claim = Frame::new(Verb::Fright).patient(Ref::Person(who)).at(world::Where::At(g.place_here())).on(world::When::Day(now.day() as u32));
    let b = Belief { claim, evidence: Evidence::Witnessed, confidence: Unit::ONE, acquired: now, teller: None, via: None, hops: 0, worn: 0 };
    g.soc.minds.learn(who, b);
    g.key(Key::Cancel, true);
    g.neighbour_approach();
    let pending = g.winter.as_ref().and_then(|w| w.approaches.pending());
    let _ = writeln!(script, "pending={:?}", pending.as_ref().map(|a| (a.who, spell(&g, a.subject.view()))));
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
fn scene_view(p: &mut Pins, seed: u64, want: Band, whole: bool) {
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
    let told: Vec<Frame> = told.into_iter().chain(Some(claim)).collect();
    observe(p, &label, &mut g, whole, &script, &told);
}

/// How loud each verb is held in each mode.
fn loudness_table() -> String {
    let modes = [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Someone), Mode::Asks(Role::Agent), Mode::AsksIf];
    let mut s = String::new();
    for verb in Verb::ALL {
        let _ = write!(s, "{verb:?}:");
        for m in modes {
            let _ = write!(s, " {}", crate::reads::loudness(&overmind::claim_of(&Frame::new(verb).mode(m))));
        }
        s.push('\n');
    }
    s
}

fn record() -> Pins {
    let mut p = Pins::default();
    put(&mut p.hearing, true, "loudness of 20 verbs in 6 modes (Fact Not Maybe Wants Asks AsksIf)", &loudness_table());
    for seed in 1..=3u64 {
        let whole = seed == 1;
        scene_talk(&mut p, seed, whole);
        scene_menus(&mut p, seed, whole);
        scene_group(&mut p, seed, whole);
        scene_board(&mut p, seed, whole);
        scene_boar(&mut p, seed, whole);
        scene_uninvited(&mut p, seed, whole);
        scene_tavern(&mut p, seed, whole);
        scene_neighbour(&mut p, seed, true, whole);
        scene_neighbour(&mut p, seed, false, whole);
        for band in [Band::Out, Band::Far, Band::Middle, Band::Near] {
            scene_view(&mut p, seed, band, whole);
        }
    }
    // The seed whose town has a group in earshot at its board (the test of `group_conversation`).
    scene_group(&mut p, 122, true);
    p
}

#[test]
fn the_recorded_behaviour_of_app_game_holds() {
    let p = record();
    golden::check("app-game-pin-lines", &p.lines);
    golden::check("app-game-pin-book", &p.book);
    golden::check("app-game-pin-hearing", &p.hearing);
    golden::check("app-game-pin-menus", &p.menus);
}

#[test]
fn the_scenes_run_twice_alike() {
    let (a, b) = (record(), record());
    assert!(a.lines == b.lines && a.book == b.book && a.hearing == b.hearing && a.menus == b.menus);
}
