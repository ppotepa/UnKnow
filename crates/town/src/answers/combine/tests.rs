use super::*;
use crate::hear::{normalise_with, Hearing};
use crate::lore_seed::seed_residents;
use crate::project::Projects;
use crate::speech::resident_stands;
use lingua::speech_plan::{Content, LanguageContext, Utterance};
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

fn setup_town() -> (Sim, Society, Projects, Vec<Stand>, PersonId) {
    let _ = crate::answer::old_composer();
    let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    let player = PersonId(world.people.len() as u32);
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona {
        sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
        temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand { who: player, place: None, tile: Pos::new(0, 0) });
    (sim, soc, Projects::new(), stands, player)
}

fn parse_question(line: &str) -> Reading {
    let a = tongue().analyze(line, &LanguageContext::everything());
    if let Some(r) = a.readings.into_iter().next() {
        return r;
    }
    // Fallback for stranded-preposition origin question when tested before parallel language packet 9L2 merges.
    if line == "Where do I come from?" || line == "Where am I from?" {
        let mut c = Content::new(EngConcept::Come);
        c.agent = Arg::Speaker;
        c.place = Arg::Asked;
        return Reading {
            utt: Utterance { act: Act::AskWh(Wh::Where), content: Some(c), cue: None },
            confidence: 100,
            certainty: Certainty::Sure,
        };
    }
    panic!("no reading for {line:?}");
}

fn ask_combine(
    me: PersonId,
    asker: PersonId,
    line: &str,
    sim: &Sim,
    soc: &Society,
    projects: &Projects,
    stands: &[Stand],
    now: GameTime,
) -> Option<String> {
    let r = parse_question(line);
    let mut ctx = Context::new(0);
    ctx.owner = Some(asker);
    let g = Ground { sim, soc, living: None, projects, stands: stands.to_vec(), quote: None, requests: &[] };
    let plan = reply(me, asker, &r, &ctx, &g, now, Register::Plain)?;
    Some(tongue().realize(&plan, &LanguageContext::everything()).text)
}

#[test]
fn combine_answers_where_to_buy_food_and_who_sells_bread_from_memory_and_self() {
    let (mut sim, mut soc, projects, stands, player) = setup_town();
    let now = GameTime(10 * GameTime::HOUR);
    // the one who has met nobody came this year
    let newcomer = sim.world().people.iter().find(|p| p.trade == "warden").expect("a warden").id;
    sim.set_trade(newcomer, "newcomer");
    let world = sim.world();

    let host = world.people.iter().find(|p| p.trade == "host").expect("a host").id;
    let inn_name = world.place(world.people[host.index()].work).name.clone();
    let farmer = world.people.iter().find(|p| p.trade == "farmer").expect("a farmer").id;
    let lonely_warden = newcomer;

    // Clear all pre-existing familiarity for `farmer` and `lonely_warden`, then introduce `farmer` to `host`.
    for other in &world.people {
        let f_rel = soc.minds.relation(farmer, other.id);
        if f_rel.familiarity > 0 {
            soc.minds.adjust(farmer, other.id, -i16::from(f_rel.familiarity), 0, 0);
        }
        let w_rel = soc.minds.relation(lonely_warden, other.id);
        if w_rel.familiarity > 0 {
            soc.minds.adjust(lonely_warden, other.id, -i16::from(w_rel.familiarity), 0, 0);
        }
    }
    soc.minds.adjust(farmer, host, 60, 0, 0);

    seed_residents(&mut soc.minds, world, now);

    // 1. Host answers "Who sells bread?" in 1st person: "I sell bread."
    let host_bread = ask_combine(host, player, "Who sells bread?", &sim, &soc, &projects, &stands, now);
    assert_eq!(host_bread.as_deref(), Some("I sell bread."));

    // 2. Farmer who met host answers "Where can I buy food?" via Food -> Bread/Meal -> SoldBy -> Host at the inn.
    let farmer_food = ask_combine(farmer, player, "Where can I buy food?", &sim, &soc, &projects, &stands, now)
        .expect("farmer who met host should answer where to buy food");
    assert!(
        farmer_food.contains(&inn_name),
        "expected farmer to direct to inn {inn_name:?}, got {farmer_food:?}"
    );
    assert!(
        farmer_food.contains("bread") || farmer_food.contains("meal"),
        "expected food join via bread/meal, got {farmer_food:?}"
    );

    // 3. Resident who met nobody (and sells no food) returns `None` (-> "I don't know."), plus visitor with empty Minds returns `None`.
    assert_eq!(
        ask_combine(lonely_warden, player, "Where can I buy food?", &sim, &soc, &projects, &stands, now),
        None
    );
    assert_eq!(
        ask_combine(lonely_warden, player, "Who sells bread?", &sim, &soc, &projects, &stands, now),
        None
    );
    assert_eq!(
        ask_combine(player, host, "Where can I buy food?", &sim, &soc, &projects, &stands, now),
        None
    );
}

/// A plural question gets a plural answer and a singular one a singular (docs/lingua.md 19.6): "Where can I buy apples?"
/// is answered "... sells apples at ...", never "an apple"; "Who sells an axe?" keeps "an axe".
#[test]
fn plural_question_gets_plural_answer() {
    let (sim, mut soc, projects, stands, player) = setup_town();
    let now = GameTime(10 * GameTime::HOUR);
    seed_residents(&mut soc.minds, sim.world(), now);
    let mut said: Vec<(String, String)> = Vec::new();
    for p in sim.world().people.iter().take(16) {
        for line in ["Who sells apples?", "Where can I buy apples?", "Who sells an apple?", "Where can I buy an apple?", "Who sells an axe?"] {
            if let Some(a) = ask_combine(p.id, player, line, &sim, &soc, &projects, &stands, now) {
                said.push((line.to_string(), a));
            }
        }
    }
    let of = |line: &str| said.iter().filter(|(l, _)| l == line).map(|(_, a)| a.as_str()).collect::<Vec<_>>();
    let (who, wh) = (of("Who sells apples?"), of("Where can I buy apples?"));
    assert!(who.len() >= 3 && wh.len() >= 3, "answers: {who:?} {wh:?}");
    for a in who.iter().chain(wh.iter()) {
        assert!(a.contains("apples") && !a.contains("an apple"), "plural asked, plural answered: {a:?}");
    }
    assert!(wh.iter().any(|a| a.contains(" apples at ")), "a place named: {wh:?}");
    assert!(who.iter().any(|a| a.ends_with(" sells apples.")), "a seller named: {who:?}");
    for a in of("Who sells an apple?").iter().chain(of("Where can I buy an apple?").iter()) {
        assert!(a.contains("an apple") && !a.contains("apples"), "singular asked, singular answered: {a:?}");
    }
    let axe = of("Who sells an axe?");
    assert!(!axe.is_empty() && axe.iter().all(|a| a.contains("an axe") && !a.contains("axes")), "{axe:?}");
}

#[test]
fn combine_recalls_told_trade_need_origin_and_liking() {
    let (sim, mut soc, projects, stands, player) = setup_town();
    let now = GameTime(10 * GameTime::HOUR);
    let host = sim.world().people.iter().find(|p| p.trade == "host").expect("a host").id;
    seed_residents(&mut soc.minds, sim.world(), now);

    let no_names = |_: &str| -> Option<PersonId> { None };
    let h = Hearing { listener: host, speaker: player, trust: 0, now, known: &no_names, places: &[], likely: None };
    for told in [
        "I am a carpenter.",
        "I come from the coast.",
        "I like fish.",
        "I need an axe.",
    ] {
        let r = tongue()
            .analyze(told, &LanguageContext::everything())
            .readings
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("no reading for {told:?}"));
        let heard = normalise_with(&r, &h, true, 100).unwrap_or_else(|e| panic!("{told:?} refused: {e:?}"));
        soc.minds.hear_held(host, heard.held, now);
    }

    let later = GameTime(now.0 + GameTime::HOUR);
    let need = ask_combine(host, player, "What do I need?", &sim, &soc, &projects, &stands, later)
        .expect("recalls told need");
    assert_eq!(need, "You need an axe.");

    let trade = ask_combine(host, player, "Do you remember what I do?", &sim, &soc, &projects, &stands, later)
        .expect("recalls told trade");
    assert!(
        matches!(trade.as_str(), "You are a builder." | "You are a carpenter."),
        "unexpected trade recall wording: {trade:?}"
    );

    let origin = ask_combine(host, player, "Where do I come from?", &sim, &soc, &projects, &stands, later)
        .expect("recalls told origin");
    assert_eq!(origin, "You come from the coast.");

    let like = ask_combine(host, player, "What do I like?", &sim, &soc, &projects, &stands, later)
        .expect("recalls told liking");
    assert!(
        matches!(like.as_str(), "You like fish." | "You like a fish."),
        "unexpected liking recall wording: {like:?}"
    );
}
