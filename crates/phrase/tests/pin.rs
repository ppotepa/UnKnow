//! Pins the present behaviour of `phrase` before it moves onto MCL (docs/lingua.md, step 3S3p).
//! The golden texts are what `phrase` said on `main` when they were recorded; a step that moves
//! one is wrong. Nothing here reads the clock or the network, and nothing is floating point.
//!
//! Each large group writes one digest line (a `Hash64` of every line of the group, so any change
//! fails) and a readable sample (every `stride`th line). The lines of the 60 frames, said at
//! wits 5, calm, seed 1, are written whole, and so is `plain` of those 60 frames.
use golden::check;
use kernel::{Hash64, PersonId, PlaceId, Unit};
use know::claim::Claim;
use phrase::{greet_up, heed, notice, plain, say, say_trade, Heed, Notice, Speaker, Thing as Goods, Utterance};
use talk::{Act, Tone};
use know::claim::build::{deed, feels};
use world::{beast, Evidence, Feeling, Stance, Namer, Who, Facet, Tension, Stuff, Moment, Site};

struct N;
const P: [&str; 8] = ["Tom", "Anna", "Edda", "Boris", "Mira", "Joss", "Olga", "Finn"];
const L: [&str; 5] = ["the well", "the tavern", "the mill", "the square", "the store"];
impl Namer for N {
    fn person(&self, id: PersonId) -> String {
        P[id.index() % 8].into()
    }
    fn place(&self, id: PlaceId) -> String {
        L[id.index() % 5].into()
    }
    fn kind(&self, k: u8) -> String {
        world::kind_word(k).into()
    }
    fn beast(&self, b: u8) -> String {
        beast::word(b).into()
    }
    fn item(&self, i: u8) -> String {
        ["knife", "bread"][i as usize % 2].into()
    }
    fn feeling(&self, f: u8) -> String {
        Feeling::from_code(f).word().into()
    }
}

const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];
const SEEDS: [u64; 3] = [1, 2, 3];
const EVIDENCE: [Option<Evidence>; 5] = [None, Some(Evidence::Hearsay), Some(Evidence::Told), Some(Evidence::Witnessed), Some(Evidence::Own)];

fn group(name: &str, lines: &[String], stride: usize, out: &mut String) {
    let mut h = Hash64::new();
    for l in lines {
        h.bytes(l.as_bytes()).u8(b'\n');
    }
    out.push_str(&format!("# {name}: {} lines, digest {:016x}, sample every {stride}\n", lines.len(), h.finish()));
    for (i, l) in lines.iter().enumerate().step_by(stride) {
        out.push_str(&format!("{i}: {l}\n"));
    }
}

fn whole(name: &str, lines: &[String], out: &mut String) {
    out.push_str(&format!("# {name}: {} lines\n", lines.len()));
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
}

fn base(v: &'static str) -> Claim {
    let mut f = Claim::event(v);
    if world::takes(v, Facet::Agent) {
        f = f.agent(Who::Person(PersonId(0)));
    }
    if world::takes(v, Facet::Patient) {
        f = f.patient(Who::Person(PersonId(1)));
    }
    if world::takes(v, Facet::Thing) {
        f = f.thing(Stuff::Coins(5));
    }
    if world::takes(v, Facet::Place) {
        f = f.at(Site::At(PlaceId(4)));
    }
    if world::takes(v, Facet::Time) {
        f = f.on(Moment::Day(8));
    }
    f
}

const MODES: [fn(&Claim) -> Claim; 6] = [
    |f| f.clone(),
    |f| f.mode(Stance::Not),
    |f| f.mode(Stance::Maybe),
    |f| f.mode(Stance::Wants(Who::Person(PersonId(3)))),
    |f| f.mode(Stance::Asks(Facet::Agent)),
    |f| f.mode(Stance::AsksIf),
];

/// Frames covering every verb in every mode, up to three to a verb (the first of four that are well formed): a full one, a bare one
/// with only the needed roles, one with the patient unknown, away from the town and long ago,
/// and one with someone for the doer.
fn frames60() -> Vec<Claim> {
    let mut out = Vec::new();
    for (i, v) in world::Gist::VERBS.into_iter().enumerate() {
        let mut mine = Vec::new();
        let full = base(v);
        let mut bare = Claim::event(v);
        for role in Facet::ALL {
            if world::needs(v, role) {
                bare = match role {
                    Facet::Agent => bare.agent(Who::Person(PersonId(2))),
                    Facet::Patient => bare.patient(Who::Someone),
                    Facet::Thing => bare.thing(Stuff::Item(1)),
                    Facet::Place => bare.at(Site::Outside),
                    Facet::Time => bare.on(Moment::Lately),
                };
            }
        }
        let mut vague = base(v);
        if world::takes(v, Facet::Patient) {
            vague = vague.patient(Who::Unknown);
        }
        if world::takes(v, Facet::Place) {
            vague = vague.at(Site::Outside);
        }
        if world::takes(v, Facet::Time) {
            vague = vague.on(Moment::LongAgo);
        }
        let someone = if world::takes(v, Facet::Agent) { full.agent(Who::Someone) } else { full.clone() };
        for (j, f) in [full, bare, vague, someone].into_iter().enumerate() {
            // The mode that comes round for this frame, or the next that makes a valid frame.
            if let Some(g) = (0..6).map(|k| MODES[(i * 4 + j + k) % 6](&f)).find(|g| g.valid()) {
                mine.push(g);
            }
        }
        mine.truncate(3);
        out.extend(mine);
    }
    out
}

fn speaker(wits: u8, tense: bool) -> Speaker {
    let mut s = Speaker { id: PersonId(0), wits, warmth: 5, tension: Tension::default() };
    if tense {
        s.tension.anxiety = Unit::ONE;
    }
    s
}

fn utterance(act: Act, tone: Tone, claim: Option<Claim>, evidence: Option<Evidence>, conf: u16, i: usize) -> Utterance {
    Utterance {
        act,
        tone,
        claim,
        evidence,
        source: i.is_multiple_of(2).then_some(PersonId(i as u32 % 4 + 1)),
        confidence: Unit(conf),
        about: Some(PersonId(3)),
    }
}

#[test]
fn say_over_the_grid() {
    let frames = frames60();
    let mut claims: Vec<Option<Claim>> = vec![None];
    claims.extend(frames.iter().cloned().map(Some));
    let mut lines = Vec::new();
    let mut i = 0usize;
    for seed in SEEDS {
        for (ci, claim) in claims.iter().enumerate() {
            for tone in TONES {
                for act in Act::ALL {
                    for wits in [0u8, 5, 8] {
                        for tense in [false, true] {
                            // The evidence and the confidence go round, so that every claim, act and
                            // tone meets each of them without the grid growing five and three times.
                            let evidence = EVIDENCE[(i + ci) % 5];
                            let conf = [10u16, 40, 90][(i / 5 + ci) % 3] * 655;
                            let u = utterance(act, tone, claim.clone(), evidence, conf, i);
                            let said = say(&u, &speaker(wits, tense), PersonId(1), 10, &N, seed);
                            lines.push(format!("s{seed} c{ci} {tone:?} {act:?} w{wits} {} e{:?} k{conf} -> {said}", if tense { "tense" } else { "calm" }, evidence));
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    let mut out = String::new();
    group("say grid", &lines, 997, &mut out);
    check("phrase-pin-say-grid", &out);
}

#[test]
fn the_sixty_frames_said_whole() {
    let frames = frames60();
    let mut out = String::new();
    let mut said = Vec::new();
    let mut plains = Vec::new();
    for (i, f) in frames.iter().enumerate() {
        said.push(format!("{i} {} => {}", f.spell_view(), say(&utterance(Act::Tell, Tone::Plain, Some(f.clone()), Some(Evidence::Witnessed), 65535, 1), &speaker(5, false), PersonId(1), 10, &N, 1)));
        plains.push(format!("{i} {}", plain(f, 10, &N)));
    }
    let mut distinct: Vec<String> = said.iter().map(|l| l.split(" => ").nth(1).unwrap().to_string()).collect();
    distinct.sort();
    distinct.dedup();
    whole("sixty frames said (Tell, plain, wits 5, calm, seed 1)", &said, &mut out);
    whole("sixty frames plain", &plains, &mut out);
    out.push_str(&format!("# distinct lines of the sixty: {}\n", distinct.len()));
    check("phrase-pin-sixty", &out);
}

#[test]
fn plain_of_every_verb_in_every_mode() {
    let mut lines = Vec::new();
    for v in world::Gist::VERBS {
        let mut set = vec![base(v), Claim::event(v)];
        if world::takes(v, Facet::Agent) {
            set.push(Claim::event(v).agent(Who::Someone));
            set.push(base(v).agent(Who::Kind(3)));
            set.push(base(v).agent(Who::Beast(beast::BOAR)));
        }
        if world::takes(v, Facet::Patient) {
            set.push(base(v).patient(Who::Unknown));
            set.push(base(v).patient(Who::Town));
        }
        if world::takes(v, Facet::Time) {
            set.push(base(v).on(Moment::Lately));
            set.push(base(v).on(Moment::About(6)));
        }
        if world::takes(v, Facet::Place) {
            set.push(base(v).at(Site::InTown));
            set.push(base(v).at(Site::Wild(2)));
        }
        for (fi, f) in set.into_iter().enumerate() {
            for (mi, m) in MODES.iter().enumerate() {
                let g = m(&f);
                if !g.valid() {
                    continue;
                }
                for today in [0u32, 8, 100] {
                    lines.push(format!("{} f{fi} m{mi} d{today} -> {}", g.spell_view(), plain(&g, today, &N)));
                }
            }
        }
    }
    let mut out = String::new();
    group("plain", &lines, 40, &mut out);
    check("phrase-pin-plain", &out);
}

#[test]
fn trade_notice_heed_and_greeting() {
    let goods = [
        Goods { name: "loaf", count: 1, price: Some(3) },
        Goods { name: "loaf", count: 3, price: None },
        Goods { name: "bread", count: 2, price: Some(1) },
        Goods { name: "pair of boots", count: 2, price: Some(12) },
        Goods { name: "berry", count: 0, price: Some(0) },
        Goods { name: "knife", count: 13, price: Some(40) },
        Goods { name: "wolf", count: 1, price: None },
    ];
    let mut trade = Vec::new();
    for seed in SEEDS {
        for (gi, g) in goods.iter().enumerate() {
            for tone in TONES {
                for act in Act::ALL {
                    for wits in [0u8, 5, 8] {
                        for tense in [false, true] {
                            trade.push(format!("s{seed} g{gi} {tone:?} {act:?} w{wits} {} -> {}", if tense { "tense" } else { "calm" }, say_trade(act, tone, g, &speaker(wits, tense), seed)));
                        }
                    }
                }
            }
        }
    }
    let steal = deed("Steal", PersonId(1), Who::Person(PersonId(2)), Stuff::None, PlaceId(1), 6);
    let notices = [
        Notice::Trouble { place: PlaceId(2), since: 4 },
        Notice::fact(&steal),
        Notice::fact(&steal.not()),
        Notice::talk(&steal),
        Notice::talk(&feels(PersonId(3), Feeling::Fear, PersonId(4))),
        Notice::Quarrel { a: PersonId(1), b: PersonId(5), day: 7 },
        Notice::Price { item: "apple", place: PlaceId(3), before: 2, now: 5 },
        Notice::Price { item: "knife", place: PlaceId(0), before: 9, now: 4 },
        Notice::Stores { days: 0 },
        Notice::Stores { days: 1 },
        Notice::Stores { days: 14 },
        Notice::Hours { place: PlaceId(4), open: 8, close: 18 },
        Notice::Quiet { day: 9 },
        Notice::Folk { count: 31 },
    ];
    let mut notes = Vec::new();
    for seed in [0u64, 1, 2, 3, 4, 5] {
        for (ni, n) in notices.iter().enumerate() {
            for today in [0u32, 10, 40] {
                notes.push(format!("s{seed} n{ni} d{today} -> {}", notice(n, today, &N, seed)));
            }
        }
    }
    let mut heeds = Vec::new();
    for first in 0..3u32 {
        for second in [None, Some(PersonId(3))] {
            for office in [None, Some(PersonId(0)), Some(PersonId(1)), Some(PersonId(4))] {
                for doubt in [false, true] {
                    let h = Heed { first: PersonId(first), second, office, doubt };
                    for who in [0u32, 1, 3] {
                        for seed in [0u64, 1, 2, 3] {
                            heeds.push(format!("{first} {:?} {:?} {doubt} by {who} s{seed} -> {}", second.map(|p| p.0), office.map(|p| p.0), heed(&h, PersonId(who), &N, seed)));
                        }
                    }
                }
            }
        }
    }
    let greets: Vec<String> = ["Edda", "the baker", "Sir Boris"].iter().flat_map(|n| (0..8u64).map(move |s| format!("{n} s{s} -> {}", greet_up(n, s)))).collect();
    let mut out = String::new();
    group("say_trade", &trade, 200, &mut out);
    whole("notice", &notes, &mut out);
    group("heed", &heeds, 20, &mut out);
    whole("greet_up", &greets, &mut out);
    check("phrase-pin-trade-notice", &out);
}
