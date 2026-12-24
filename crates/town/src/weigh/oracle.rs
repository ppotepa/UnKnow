use know::fx::GistForms;
use overmind::claim_of;
use super::*;
use world::Gist;

pub fn threat_old(f: &Gist) -> u32 {
    let base = match f.verb {
        "Attack" => 100,
        "Kill" if matches!(f.patient, Who::Person(_) | Who::Kind(_) | Who::Someone) => 100,
        "Ruin" => 70,
        "Steal" => 60,
        "Frighten" => 50,
        "Insult" | "Quarrel" => 30,
        _ => 0,
    };
    match f.mode {
        Stance::Fact => base,
        Stance::Maybe => base / 2,
        _ => 0,
    }
}

pub fn nearness_old(who: PersonId, f: &Gist, sim: &Sim, soc: &Society) -> u32 {
    let me = sim.world().person(who);
    if f.done_to() == Some(who) {
        100
    } else if soc.minds.kin_of(who).iter().any(|&k| f.done_to() == Some(k)) {
        75
    } else if f.spot().is_some_and(|p| p == me.work || p == me.home) {
        60
    } else if f.spot().is_some() {
        35
    } else if matches!(f.place, Site::Outside | Site::InTown | Site::Wild(_)) {
        30
    } else {
        20
    }
}

fn vague_old(f: &Gist) -> u32 {
    let agent = !matches!(f.agent, Who::Person(_) | Who::Beast(_) | Who::Town);
    let place = !matches!(f.place, Site::At(_) | Site::Near(_) | Site::Wild(_));
    let time = !matches!(f.time, Moment::Day(_));
    agent as u32 + place as u32 + time as u32
}

pub fn could_fill_old(who: PersonId, want: &Gist, soc: &Society) -> bool {
    let trade = soc.trades[who.index()].as_str();
    match want.verb {
        "Kill" | "Hunt" => soc.people[who.index()].sheet.attribute(Attribute::Body) >= 6 || trade == "warden",
        "Need" | "Borrow" | "Give" => match want.thing {
            Stuff::Item(i) => stock_for(trade).iter().any(|&(it, _)| it as u8 == i),
            Stuff::Help | Stuff::Work => true,
            _ => false,
        },
        _ => false,
    }
}

fn to_people_old(f: &Gist) -> bool {
    f.verb != "Ruin" && !f.is_hunt()
}

fn wish_old(f: &Gist) -> Option<PersonId> {
    match f.mode {
        Stance::Wants(Who::Person(p)) => Some(p),
        _ => None,
    }
}

pub fn press_old(who: PersonId, f: &Gist, sim: &Sim, soc: &Society) -> [u8; 5] {
    let threat = threat_old(f);
    let near = nearness_old(who, f, sim, soc);
    let safety = threat * near / 100;
    let farm = f.spot().is_some_and(|p| sim.world().place(p).kind == PlaceKind::Farm);
    let mine = sim.world().person(who).work;
    let ruin = f.verb == "Ruin" && matches!(f.thing, Stuff::Fields | Stuff::Stores) && f.mode == Stance::Fact;
    let food = if ruin && f.spot() == Some(mine) {
        70
    } else if ruin {
        45
    } else if threat > 0 && farm {
        30
    } else {
        0
    };
    let close: Vec<PersonId> = friends(who, soc).into_iter().chain(soc.minds.kin_of(who).iter().copied()).collect();
    let victim = f.done_to().filter(|&p| p != who && close.contains(&p));
    let belonging = if victim.is_some() && threat > 0 {
        60
    } else if f.feeling() == Some(Feeling::Contempt) && f.done_to().is_some_and(|p| soc.minds.kin_of(who).contains(&p)) {
        50
    } else if f.is_deed() && f.doer().is_some_and(|p| close.contains(&p)) {
        20
    } else {
        0
    };
    let fill = wish_old(f).is_some_and(|p| p != who && could_fill_old(who, f, soc));
    let regard = if fill { 50 } else if f.is_hunt() { 30 } else { threat / 4 };
    let curiosity = 10 + 15 * vague_old(f);
    [safety, food, belonging, regard, curiosity].map(|v| v.min(100) as u8)
}

fn tell_whom_old(sc: &Scene, who: PersonId, f: &Gist) -> Option<PersonId> {
    let close = |p: PersonId| sc.soc.minds.kin_of(who).contains(&p) || friends(who, sc.soc).contains(&p);
    let fresh = |p: PersonId| p != who && sc.here(p) && sc.soc.minds.holds(p, f).is_none();
    if let Some(p) = f.done_to().filter(|&p| close(p) && fresh(p)) {
        return Some(p);
    }
    sc.office.filter(|&p| threat_old(f) > 0 && fresh(p))
}

fn ask_whom_old(sc: &Scene, who: PersonId, f: &Gist) -> Option<PersonId> {
    let b = sc.soc.minds.holds(who, f)?;
    b.teller.filter(|&p| p != who && sc.here(p))
}

fn request_old(sc: &Scene, posted: &[Gist], who: PersonId, f: &Gist, threat: u32) -> Option<Intent> {
    let Who::Beast(b) = f.agent else { return None };
    let me = sc.sim.world().person(who);
    let mine = f.done_to() == Some(who) || sc.soc.minds.concerns(who, f) || f.spot() == Some(me.work);
    let coins = sc.soc.goods[who.index()].coins / 3;
    if threat == 0 || !mine || coins < 2 {
        return None;
    }
    let want = Gist::new("Kill").agent(Who::Someone).patient(Who::Beast(b)).mode(Stance::Wants(Who::Person(who)));
    if posted.contains(&want) {
        return None;
    }
    Some(Intent::Request { want: claim_of(&want), reward: coins.min(15) as u16 })
}

pub fn options_old(sc: &Scene, posted: &[Gist], who: PersonId, f: &Gist, today: u32) -> Vec<Intent> {
    let mut out = Vec::new();
    let threat = threat_old(f);
    let me = sc.sim.world().person(who);
    if let Some(to) = tell_whom_old(sc, who, f) {
        out.push(Intent::Tell { to, claim: claim_of(f) });
    }
    let kin = sc.soc.minds.kin_of(who).iter().any(|&k| sc.here(k) && sc.soc.minds.holds(k, f).is_none());
    if threat > 0 && kin {
        out.push(Intent::Warn { claim: claim_of(f) });
    }
    if let Some(place) = f.spot().filter(|&p| threat >= 50 && to_people_old(f) && p != me.home && p != me.work) {
        let until = today + if f.done_to() == Some(who) { 4 } else { 2 };
        out.push(Intent::Avoid { place, until });
    }
    if vague_old(f) > 0 {
        if let Some(of) = ask_whom_old(sc, who, f) {
            out.push(Intent::Ask { of, claim: claim_of(f) });
        }
    }
    let on_board = posted.iter().any(|p| p.covers(f) || f.covers(p));
    if threat > 0 && to_people_old(f) && f.spot().is_some() && f.mode == Stance::Fact && !on_board {
        out.push(Intent::Post { claim: claim_of(f) });
    }
    if let Some(r) = request_old(sc, posted, who, f, threat) {
        out.push(r);
    }
    if let Some(to) = wish_old(f).filter(|&p| p != who && sc.here(p) && could_fill_old(who, f, sc.soc)) {
        let thing = if matches!(f.verb, "Kill" | "Hunt") { Stuff::Help } else { f.thing };
        out.push(Intent::Offer { to, thing });
    }
    out.push(Intent::Nothing);
    out
}
