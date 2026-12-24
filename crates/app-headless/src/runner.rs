//! The plain run: option dispatch, the simulation and its report (moved out of `main.rs`).

use super::*;
use crate::planting::{plant, planted_holders};

pub(crate) fn run(options: run_options::Options) -> std::io::Result<()> {
    use crate::run_setup::Mode;

    lingua::english::choose::set_on(options.lingua_choose);
    let (options, mode) = run_setup::prepare(options)?;
    match mode {
        Mode::Probe(setup) => {
            probe::run(setup);
            Ok(())
        }
        Mode::Resume(path) => save::cli_resume(&path, options.days),
        Mode::Save { at, path } => save::cli_save(
            &options.params, &options.opts, &options.without, options.script.as_deref(),
            options.fixture_word.as_deref(), at, &path,
        ),
        Mode::RecordOptions(path) => verify::record_options_run(
            &options.params, &options.opts, &options.without, options.script.as_deref(), options.days, &path,
        ),
        Mode::Simulate => simulate(options),
    }
}

fn simulate(options: run_options::Options) -> std::io::Result<()> {
    let run_options::Options {
        params, days, log_path, record_path, record_run_path, train_log_path, leader_word,
        remove_person, newcomer, integration_word, script, speech_log_path, predict_log_path,
        pairs_path, events_path, retain, timing, lingua_choose, speech_metrics, player_script,
        plant_rumour, plant_false, memory_cap, minds, without, fixture, opts, middle, ..
    } = options;
    let mut file = log_path.as_deref().map(LogFile::create).transpose()?;
    // Each export owns its file. Refuse to mix separate runs or overwrite an alias of the log.
    let choices = record_path.map(std::fs::File::create_new).transpose()?.map(BufWriter::new);
    let run_choices = record_run_path.map(std::fs::File::create_new).transpose()?;
    if let Some(output) = &mut file { output.retain = retain; }
    let journal = if file.is_some() { Journal::on(&format!("days:{days} headless ")) } else { Journal::off() };
    let setup = RunSetup { days, capture_choices: false, group_conversations: opts.group, minds, middle, lived: 0 };
    let mut town = match fixture {
        Some((with_player, far)) => Town::from_flour(town::fixtures::flour_with(with_player, params.seed, far), params.seed, journal, file, minds, choices, false),
        None => Town::start(&params, journal, file, choices, run_choices, setup)?,
    };
    opts.configure(&mut town, &params, fixture.is_some(), &without);
    if let Some(path) = train_log_path.as_deref() { town.enable_train_log(path, params.seed)?; }
    if let Some(word) = newcomer {
        // a person number, or a trade: the first person with it becomes a newcomer: a stranger to the town, the town strangers to them
        let who = match word.parse::<u32>() {
            Ok(n) => n,
            Err(_) => town.sim.world().people.iter().position(|p| p.trade == word).map(|i| i as u32)
                .ok_or_else(|| std::io::Error::other(format!("--newcomer {word}: no person has that trade")))?,
        };
        if who as usize >= town.sim.world().people.len() {
            return Err(std::io::Error::other("--newcomer names a person who is not in the town"));
        }
        let was = town.sim.world().people[who as usize].trade.clone();
        town.sim.set_trade(kernel::PersonId(who), "newcomer");
        town.soc.minds.forget_person(kernel::PersonId(who));
        println!("newcomer: person {who} (was {was})");
    }
    if let Some(word) = remove_person {
        // a person number, or a trade ("baker": the first person with that trade)
        let who = match word.parse::<u32>() {
            Ok(n) => n,
            Err(_) => town.sim.world().people.iter().position(|p| p.trade == word).map(|i| i as u32)
                .ok_or_else(|| std::io::Error::other(format!("--remove-person {word}: no person has that trade")))?,
        };
        if who as usize >= town.sim.world().people.len() {
            return Err(std::io::Error::other("--remove-person names a person who is not in the town"));
        }
        println!("removed person {who} (trade {})", town.sim.world().people[who as usize].trade);
        let who = kernel::PersonId(who);
        town.life.remove_person(who);
        if let Some(run) = town.leader.as_mut() { run.chain.remove(who); }
    }
    let integration_who = integration_word.as_deref().and_then(|w| {
        let who = integration::choose(w, &town.sim.world().people);
        if who.is_none() { eprintln!("--integration {w}: nobody in this town matches; nobody is measured"); }
        who
    });
    if timing { town.enable_timing(); }
    if speech_metrics { town.enable_metrics(); }
    if player_script {
        return if player_script::run(&mut town, days) { Ok(()) } else { std::process::exit(1) };
    }
    if let Some(path) = script {
        if speech_metrics {
            return metrics::run_script(&mut town, &path);
        }
        return chat_script::run(&mut town, &path);
    }
    report_run(town, ReportOptions {
        seed: params.seed, days, speech_log_path, events_path, predict_log_path, pairs_path,
        plant_rumour, plant_false, memory_cap, integration_who, lingua_choose,
        show_trades: leader_word.is_some(), memory_on: opts.features.memory, speech_metrics,
    })
}

struct ReportOptions {
    seed: u64,
    days: u32,
    speech_log_path: Option<String>,
    events_path: Option<String>,
    predict_log_path: Option<String>,
    pairs_path: Option<String>,
    plant_rumour: Option<(u32, u32)>,
    plant_false: Option<(u32, u32)>,
    memory_cap: Option<usize>,
    integration_who: Option<PersonId>,
    lingua_choose: bool,
    show_trades: bool,
    memory_on: bool,
    speech_metrics: bool,
}

fn report_run(mut town: Town, options: ReportOptions) -> std::io::Result<()> {
    let ReportOptions {
        seed, days, speech_log_path, events_path, predict_log_path, pairs_path, plant_rumour,
        plant_false, memory_cap, integration_who, lingua_choose, show_trades, memory_on, speech_metrics,
    } = options;
    let mut speech_logs: Vec<speechlog::SpeechLog> = Vec::new();
    if let Some(path) = speech_log_path.as_deref() { speech_logs.push(speechlog::SpeechLog::create(path)?); }
    if let Some(path) = events_path.as_deref() {
        town.events = Some(BufWriter::new(std::fs::File::create_new(path)?));
        speech_logs.push(speechlog::SpeechLog::create(&format!("{path}.said"))?);
    }
    let mut predict_log = predict_log_path.as_deref().map(predictlog::PredictLog::create).transpose()?;
    let mut pairs_log = pairs_path.as_deref().map(|p| pairs::PairsLog::create(p, seed, days)).transpose()?;
    let world = town.sim.world();
    println!("world {} seed {seed} hash {:016x}", world.name, world.hash());
    println!("places {} people {}", world.places.len(), world.people.len());
    match town.sim.trouble() {
        Some(t) => println!("trouble {:?} lair ({}, {}) since day {} severity {}", t.kind, t.lair.x, t.lair.y, t.since, t.severity),
        None => println!("no trouble"),
    }
    println!("day  anxiety irritab suspicion  level  talks quarrels incidents tellings attacks  out-noon out-19:30");
    let (mut talks_sum, mut quarrels_sum, mut mood_sum) = (0u32, 0u32, 0u32);
    for day in 1..=days {
        let mut tally = Tally::default();
        for (planted, rumour) in [(plant_rumour, true), (plant_false, false)] {
            if let Some((who, _)) = planted.filter(|p| p.1 == day) {
                plant(&mut town, who, rumour, day);
                println!("     planted {} in person {who}", if rumour { "a rumour" } else { "a false belief" });
            }
        }
        // The run starts at 06:00, so six hours in is noon.
        advance_logged(&mut town, 6 * 3600, &mut tally, &mut speech_logs)?;
        let outdoors = town.sim.bodies().iter().filter(|b| b.inside().is_none()).count();
        // Seven and a half hours later it is 19:30, when people are out for the evening.
        advance_logged(&mut town, 27_000, &mut tally, &mut speech_logs)?;
        let evening = town.sim.bodies().iter().filter(|b| b.inside().is_none()).count();
        advance_logged(&mut town, 18 * 3600 - 27_000, &mut tally, &mut speech_logs)?;
        if let Some(n) = memory_cap { town.soc.minds.cap_held(n); }
        for (planted, rumour) in [(plant_rumour, true), (plant_false, false)] {
            if let Some((who, from)) = planted.filter(|p| p.1 <= day) {
                println!("     planted-held {} day {day} holders {}", if rumour { "rumour" } else { "false" }, planted_holders(&town, who, rumour, from));
            }
        }
        if let Some(who) = integration_who {
            println!("{}", integration::line(&town.soc.minds, town.sim.world().people.len(), who, day, &tally.by_person));
        }
        if let Some(log) = &mut predict_log { log.append(&town, day)?; }
        if let Some(log) = &mut pairs_log { log.append(day)?; }
        let m = town.sim.mood();
        let Tally { talks, quarrels, incidents, tellings, attacks, .. } = tally;
        (talks_sum, quarrels_sum, mood_sum) = (talks_sum + talks, quarrels_sum + quarrels, mood_sum + percent(m.level()));
        println!(
            "{day:>3}  {:>6}% {:>6}% {:>8}% {:>4}%  {talks:>5} {quarrels:>8} {incidents:>9} {tellings:>8} {attacks:>7}  {outdoors:>8} {evening:>9}",
            percent(m.anxiety),
            percent(m.irritability),
            percent(m.suspicion),
            percent(m.level())
        );
        println!("     stores {} strain {}% trouble {}", town.sim.stores(), percent(town.sim.strain().level()), town.sim.trouble().is_some());
        if let Some((hungry, people)) = hungry_count(&town) { println!("     hungry {hungry} of {people}"); }
        if let Some(line) = town.state.as_ref().and_then(|s| s.last.as_deref()) { println!("     {line}"); }
        if let Some(line) = town.state.as_ref().and_then(|s| s.reward.as_deref()) { println!("     {line}"); }
        if let Some(line) = town.person.as_ref().and_then(|w| w.last.as_deref()) { println!("     {line}"); }
        if let Some(line) = town.leader.as_ref().and_then(|r| r.last.as_deref()) { println!("     {line}"); }
        if std::env::var_os("UKNOWN_FOOD_TRACE").is_some() {
            if let Some(l) = town.life.living() { println!("     food {}", l.trace(town.sim.world())); }
        }
    }
    for log in speech_logs { log.finish()?; }
    town.finish_events()?;
    if let Some(log) = predict_log { log.finish()?; }
    if let Some(n) = town.finish_train_log()? { println!("train log: {n} weighings"); }
    if let Some(log) = pairs_log { log.finish()?; }
    if lingua_choose { let (calls, changed, fell) = lingua::english::choose::stats(); eprintln!("lingua-choose calls {calls} changed {changed} fell-back {fell}"); }
    println!("groups {} world mood level {}%", town.sim.groups().len(), percent(town.sim.world_mood().level()));
    if let Some(receipt) = town.end()? { println!("{}", receipt.recorded_line()); }
    if let Some(l) = town.life.living() {
        let b = l.ledger.balance(&l.things);
        let flows: Vec<String> = b.kinds.iter().filter(|k| k.1 != 0 || k.2 != 0).map(|(k, i, o, n)| format!("{} +{i} -{o} ={n}", k.name())).collect();
        if days == bands::DAYS {
            let loaves = b.kinds.iter().find(|k| k.0.name() == "loaf").map(|k| k.2 as u32);
            println!("{}", bands::report(talks_sum, quarrels_sum, mood_sum, loaves));
        }
        println!("living: terrain rev {} coins {} of {} declared; {}", l.terrain.rev(), b.coins_total, b.coins_declared, flows.join(", "));
        for pr in town.life.projects().list() {
            println!("living: project {} {:?} by {} done {}/{} pledges {} state {:?}", pr.id.0, pr.kind, pr.proposer.0, pr.done, pr.plan.len(), pr.pledges.len(), pr.state);
        }
        if std::env::var_os("UKNOWN_FOOD_TRACE").is_some() { println!("living: pays into host / out of host / other (count, coins) {:?}", l.pay_summary(town.sim.world())); }
        println!("living: reconcile {}", match l.reconcile() { Ok(()) => "ok".to_string(), Err(e) => e });
    }
    if let Some(r) = &town.leader { println!("{}", r.summary(&town)); println!("{}", r.orders()); }
    if show_trades { println!("trades {}", leader_run::trades(&town)); }
    if memory_on {
        let folk = town.sim.world().people.len();
        let without: usize = (0..folk as u32).map(|i| town.soc.minds.rumours_without_source(kernel::PersonId(i)).len()).sum();
        println!("memory: {} rumours kept after their source, {} held now without one", town.soc.minds.rumours_made(), without);
    }
    println!("state hash {:016x}", town.hash());
    if let Some(m) = town.life.minds() {
        // Read-only: what the network's decision heads counted; never in the hash.
        let t = m.head_tally();
        let heads: Vec<String> = town::minds::HeadName::ALL.iter().map(|h| format!("{}={}", h.name(), t.differs[*h as usize])).collect();
        println!("minds decisions {} net-vs-rules {} differs-without {}", t.decisions, t.net_vs_rules, heads.join(" "));
    }
    if std::env::var_os("UKNOWN_COMPOSER_STATS").is_some() { for (k, n) in lingua::english::composer_stats() { println!("composer {n}\t{k}"); } println!("composer old-realizer calls {}", lingua::english::old_realizer_calls()); }
    if speech_metrics { metrics::report(&town, None); }
    if let Some(t) = &town.timing {
        println!("{}", t.minutes.line("game_minute"));
        println!("{}", t.mornings.line("morning"));
    }
    Ok(())
}
