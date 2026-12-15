//! Pins the present behaviour of `talk` before it moves onto MCL (lingua.md 13.3, step 3S3p).
//! The golden texts are what `talk` did on `main` when they were recorded; a step that moves
//! one is wrong. Nothing here reads the clock, a file (but the golden ones) or the network, and
//! nothing is floating point: every draw is the game's own `kernel::draw_below`.
//!
//! Each group writes one digest line (a `Hash64` of every line of the group, so any change
//! fails) and, beside it, a readable sample (every `stride`th line, so a diff shows what
//! changed). The names of the acts and tones and the lever table are written whole.
use golden::check;
use kernel::{draw_below, stream, Hash64, PersonId, PlaceId, Unit};
use talk::{contest, read, weigh, Act, Circle, Group, Move, Outcome, Standing, Talk, Tone, CIRCLE_MEMBER_LIMIT, CIRCLE_TURN_LIMIT};
use know::claim::Claim;
use world::social::{deed, feels};
use world::{Mode, Ref, Relation, Role, Sheet, Skill, Temperament, Tension, Thing, Verb};

/// The tag of this file's draws.
const TAG: u64 = 0x5441_4C50;
const SEEDS: [u64; 3] = [1, 2, 3];
const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];

fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 {
    draw_below(seed, stream::TALK, a, b, TAG, n)
}

fn p(n: u32) -> PersonId {
    PersonId(n)
}

/// One group of lines: a digest of all of them, and a sample of every `stride`th.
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

/// The six kinds of topic, and none.
fn topics() -> [Option<Claim>; 7] {
    let steal = deed(Verb::Steal, p(1), Ref::Person(p(2)), Thing::Coins(3), PlaceId(2), 5);
    [
        None,
        Some(Claim::from_frame(&steal)),
        Some(Claim::from_frame(&feels(p(3), world::Feeling::Trust, p(1)))),
        Some(Claim::from_frame(&steal.mode(Mode::AsksIf))),
        Some(Claim::from_frame(&steal.mode(Mode::Asks(Role::Agent)))),
        Some(Claim::from_frame(&steal.mode(Mode::Not))),
        Some(Claim::from_frame(&world::social::incident(1, PlaceId(0), 3))),
    ]
}

fn temper(v: u16) -> Temperament {
    Temperament { openness: Unit(v), discipline: Unit(65535 - v), sociability: Unit(v / 2), warmth: Unit(v / 3 * 2), neuroticism: Unit(v) }
}

fn sheet(seed: u64, who: u64) -> Sheet {
    let mut a = [5u8; 7];
    for (i, x) in a.iter_mut().enumerate() {
        *x = 1 + pick(seed, who, i as u64, 10) as u8;
    }
    let marked = [Skill::Speak, Skill::ALL[pick(seed, who, 20, 6) as usize], Skill::Guile];
    Sheet::new(a, marked)
}

fn tension(seed: u64, who: u64) -> Tension {
    Tension { anxiety: Unit(pick(seed, who, 30, 65536) as u16), irritability: Unit(pick(seed, who, 31, 65536) as u16), suspicion: Unit(pick(seed, who, 32, 65536) as u16) }
}

fn standing(seed: u64, k: u64) -> Standing {
    Standing {
        relation: Relation { familiarity: pick(seed, k, 40, 101) as u8, liking: (pick(seed, k, 41, 201) as i32 - 100) as i8, trust: (pick(seed, k, 42, 201) as i32 - 100) as i8 },
        tension: tension(seed, k + 500),
        temperament: temper(pick(seed, k, 43, 65536) as u16),
        mood: Unit(pick(seed, k, 44, 65536) as u16),
        pushed: pick(seed, k, 45, 4) as u8,
        contradicts: pick(seed, k, 46, 3) == 0,
    }
}

fn mv(act: Act, tone: Tone, topic: Option<Claim>) -> Move {
    Move { actor: p(1), target: p(2), act, tone, topic }
}

fn tell(c: &Option<Claim>) -> String {
    c.as_ref().map_or("-".to_string(), |c| c.view().spell())
}

fn hash_of_talk(t: &Talk) -> u64 {
    let mut h = Hash64::new();
    t.hash_into(&mut h);
    h.finish()
}

fn hash_of_circle(c: &Circle) -> u64 {
    let mut h = Hash64::new();
    c.hash_into(&mut h);
    h.finish()
}

#[test]
fn the_acts_the_tones_and_the_levers() {
    let mut out = String::new();
    let mut lines = Vec::new();
    for (i, a) in Act::ALL.iter().enumerate() {
        let r = read(&mv(*a, Tone::Plain, None), false, 0);
        lines.push(format!("act {i} {a:?} name \"{}\" group {:?} levers {:?}", a.name(), a.group(), r.levers));
    }
    for t in TONES {
        let levers: Vec<String> = Act::ALL.iter().map(|a| format!("{:?}", read(&mv(*a, t, None), false, 0).levers)).collect();
        lines.push(format!("tone {t:?} as u8 {} levers {}", t as u8, levers.join(" ")));
    }
    for g in [Group::Contact, Group::Information, Group::ThirdParties, Group::Exchange, Group::Regard, Group::Pressure, Group::Belonging] {
        let names: Vec<&str> = Act::ALL.iter().filter(|a| a.group() == g).map(|a| a.name()).collect();
        lines.push(format!("group {g:?} {}", names.join(" | ")));
    }
    lines.push(format!("limits {CIRCLE_MEMBER_LIMIT} {CIRCLE_TURN_LIMIT} acts {}", Act::ALL.len()));
    for l in &lines {
        out.push_str(l);
        out.push('\n');
    }
    check("talk-pin-acts", &out);
}

#[test]
fn read_weigh_and_contest_over_the_grid() {
    let mut reads = Vec::new();
    let mut weighs = Vec::new();
    for seed in SEEDS {
        let (sp, li) = (sheet(seed, 1), sheet(seed, 2));
        let (spt, st) = (tension(seed, 1), standing(seed, 7));
        for (ti, topic) in topics().iter().enumerate() {
            for tone in TONES {
                for (ai, act) in Act::ALL.iter().enumerate() {
                    for (fi, known_false) in [false, true].into_iter().enumerate() {
                        let audience = (ai % 3) as u8;
                        let m = mv(*act, tone, topic.clone());
                        let r = read(&m, known_false, audience);
                        let tag = format!("s{seed} t{ti} {tone:?} {act:?} f{fi} a{audience}");
                        reads.push(format!("{tag} -> {r:?}"));
                        let mut st = st;
                        st.pushed = ((ai + ti) % 4) as u8;
                        st.contradicts = (ai + fi) % 5 == 0;
                        let w = weigh(&m, &r, &sp, spt, &li, &st);
                        let chance = pick(seed, 100 + ai as u64, ti as u64, 65536) as u16;
                        let fortune = pick(seed, 200 + ai as u64, ti as u64, 12) as u8;
                        let o = contest(w, chance, fortune);
                        weighs.push(format!("{tag} -> power {} resistance {} chance {chance} fortune {fortune} {o:?}", w.power, w.resistance));
                    }
                }
            }
        }
    }
    let mut out = String::new();
    group("read", &reads, 50, &mut out);
    group("weigh and contest", &weighs, 50, &mut out);
    // Contest alone, over a regular grid of weights, chances and fortunes.
    let mut contests = Vec::new();
    for power in [0u16, 10, 100, 400, 65535] {
        for resistance in [0u16, 10, 100, 400, 65535] {
            for chance in [0u16, 16384, 32768, 49152, 65535] {
                for fortune in [0u8, 1, 5, 10, 200] {
                    let o = contest(talk::Weight { power, resistance }, chance, fortune);
                    contests.push(format!("{power} {resistance} {chance} {fortune} {o:?}"));
                }
            }
        }
    }
    group("contest grid", &contests, 25, &mut out);
    check("talk-pin-grid", &out);
}

#[test]
fn a_talk_over_scripted_moves() {
    let tops = topics();
    let mut lines = Vec::new();
    for seed in SEEDS {
        let mut t = Talk::new();
        for i in 0..100u64 {
            let act = Act::ALL[pick(seed, i, 1, 28) as usize];
            let tone = TONES[pick(seed, i, 2, 4) as usize];
            let topic = tops[pick(seed, i, 3, 7) as usize].clone();
            let m = mv(act, tone, topic.clone());
            let admits = t.admits(&m);
            let mut line = format!("s{seed} #{i} {act:?} {tone:?} {} admits {admits} over {} pushed {}", tell(&topic), t.over(), t.pushed(topic.as_ref()));
            if admits {
                let outcome = [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens][pick(seed, i, 4, 4) as usize];
                let changed = pick(seed, i, 5, 3) != 0;
                t.note(&m, outcome, changed);
                line.push_str(&format!(" noted {outcome:?} changed {changed}"));
            }
            line.push_str(&format!(" | exchanges {} wall {} over {} hash {:016x}", t.exchanges(), t.wall(), t.over(), hash_of_talk(&t)));
            lines.push(line);
            if t.over() && pick(seed, i, 6, 2) == 0 {
                t = Talk::new();
                lines.push(format!("s{seed} new talk hash {:016x}", hash_of_talk(&t)));
            }
        }
    }
    let mut out = String::new();
    group("talk", &lines, 10, &mut out);
    check("talk-pin-talk", &out);
}

#[test]
fn a_circle_over_scripted_moves() {
    let tops = topics();
    let mut lines = Vec::new();
    for seed in SEEDS {
        let mut c = Circle::new(p(0), p(1)).unwrap();
        for k in 2..5 {
            c.join(p(k));
        }
        lines.push(format!("s{seed} new with self {:?} start hash {:016x}", Circle::new(p(2), p(2)).map(|c| c.members().len()), hash_of_circle(&c)));
        for i in 0..100u64 {
            let who = p(pick(seed, i, 1, 7));
            let line = match pick(seed, i, 2, 8) {
                0 => format!("join {} {}", who.0, c.join(who)),
                1 if i % 2 == 0 => format!("leave {} {}", who.0, c.leave(who)),
                _ => {
                    let act = Act::ALL[pick(seed, i, 3, 28) as usize];
                    let m = Move { actor: who, target: p(pick(seed, i, 4, 7)), act, tone: TONES[pick(seed, i, 5, 4) as usize], topic: tops[pick(seed, i, 6, 7) as usize].clone() };
                    let admits = c.admits(&m);
                    let line = (m.actor.0, m.target.0, m.tone, tell(&m.topic));
                    let noted = c.note(m);
                    format!("move {}>{} {act:?} {:?} {} admits {admits} noted {noted}", line.0, line.1, line.2, line.3)
                }
            };
            let members: Vec<String> = c.members().iter().map(|m| m.0.to_string()).collect();
            lines.push(format!("s{seed} #{i} {line} | members [{}] turns {} hash {:016x}", members.join(","), c.turns().len(), hash_of_circle(&c)));
            if c.turns().len() >= CIRCLE_TURN_LIMIT && i % 3 == 0 {
                c = Circle::new(p(pick(seed, i, 7, 3)), p(3 + pick(seed, i, 8, 3))).unwrap();
                for k in 0..6 {
                    c.join(p(k));
                }
            }
        }
    }
    let mut out = String::new();
    group("circle", &lines, 10, &mut out);
    check("talk-pin-circle", &out);
}
