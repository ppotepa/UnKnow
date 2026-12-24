//! The notices and drafts the day gives the board.

use super::*;

impl Life {
    /// The entries the simulation's state gives this morning, most pressing first.
    pub(super) fn notices(&self, sim: &Sim, soc: &Society, board: &Board) -> Vec<(Notice, Option<Claim>)> {
        let today = sim.now().day() as u32;
        let yesterday = today.saturating_sub(1);
        let mut out: Vec<(Notice, Option<Claim>)> = Vec::new();
        if let Some(t) = sim.trouble() {
            let place = hunt_place(sim.world(), board);
            let since = t.since as u32;
            out.push((Notice::Trouble { place, since }, Some(incident_claim(incident::BOAR, place, since))));
        }
        // Deeds of the hunt that someone besides the doer knows of.
        let mut deeds: Vec<Claim> = Vec::new();
        for p in 0..soc.people.len() as u32 {
            for b in soc.minds.held_of(PersonId(p)) {
                if b.claim.gist().is_hunt() && b.claim.gist().is_deed() {
                    let c = b.claim.clone();
                    if !deeds.contains(&c) && holders_claim(soc, &c) > 0 {
                        deeds.push(c);
                    }
                }
            }
        }
        deeds.sort();
        // A blurred account of a deed the board already names in full is left out.
        let all = deeds.clone();
        deeds.retain(|d| !all.iter().any(|o| o != d && o.covers(d)));
        out.extend(deeds.into_iter().map(|c| (Notice::fact(&c), Some(c))));
        let log = &self.days.yesterday;
        let mut seen: Vec<(u8, PlaceId)> = Vec::new();
        for &(what, place) in &log.incidents {
            if !seen.contains(&(what, place)) && seen.len() < 2 {
                seen.push((what, place));
                let c = incident_claim(what, place, yesterday);
                out.push((Notice::fact(&c), Some(c)));
            }
        }
        for &(a, b) in log.quarrels.iter().take(2) {
            out.push((Notice::Quarrel { a, b, day: yesterday }, Some(feeling_claim(a, Feeling::Contempt, b))));
        }
        let mut talk: Vec<_> = soc.town.rumours().iter().filter(|r| r.claim.gist().is_deed()).collect();
        talk.sort_by(|a, b| b.strength.cmp(&a.strength).then(a.claim.cmp(&b.claim)));
        let said: Vec<Claim> = talk.iter().map(|r| r.claim.clone()).filter(|c| !out.iter().any(|(_, o)| o.as_ref() == Some(c))).take(2).collect();
        out.extend(said.into_iter().map(|c| (Notice::talk(&c), Some(c))));
        if log.day > 0 && log.incidents.is_empty() && log.quarrels.is_empty() {
            out.push((Notice::Quiet { day: yesterday }, None));
        }
        out.push((Notice::Stores { days: sim.stores() / STORES_PER_DAY }, None));
        for kind in [PlaceKind::Store, PlaceKind::Square] {
            if let Some(n) = hours(sim.world(), soc, kind) {
                out.push((n, None));
            }
        }
        out.push((Notice::Folk { count: sim.bodies().len() as u16 }, None));
        // When little happened, more of what the town talks about fills the board.
        let more: Vec<Claim> = talk
            .iter()
            .map(|r| r.claim.clone())
            .chain(soc.town.rumours().iter().filter(|r| r.claim.gist().is_feeling()).map(|r| r.claim.clone()))
            .filter(|c| !out.iter().any(|(_, o)| o.as_ref() == Some(c)))
            .collect();
        out.extend(more.into_iter().map(|c| (Notice::talk(&c), Some(c))));
        out
    }

    /// Prices that moved since the last morning, at most two.
    pub(super) fn price_notices(&self, sim: &Sim, soc: &Society) -> Vec<Notice> {
        let Some(k) = price_keeper(sim.world(), soc) else { return Vec::new() };
        let place = sim.world().person(k).work;
        let mut out = Vec::new();
        for (item, now) in prices_now(sim, soc) {
            if let Some(&(_, before)) = self.days.prices.iter().find(|p| p.0 == item) {
                if before != now && out.len() < 2 {
                    out.push(Notice::Price { item: item.name(), place, before, now });
                }
            }
        }
        out
    }

    /// The words of a posted warning: the frame as the board says it, and who posted it.
    pub(crate) fn warning_text(&self, p: &Posted, sim: &Sim) -> String {
        let names = SpeechNames { world: sim.world() };
        let today = sim.now().day() as u32;
        let said = phrase::notice(&Notice::fact(&p.claim), today, &names, self.seed ^ (p.mark as u64) << 8);
        format!("{said} Posted by {}.", world::Namer::person(&names, p.author))
    }

    /// The entries the town's state gives now, in every section, most pressing first in each.
    pub(super) fn drafts(&self, cx: &Ctx) -> Vec<Draft> {
        let today = cx.sim.now().day() as u32;
        let names = SpeechNames { world: cx.sim.world() };
        let mut out: Vec<Draft> = self.posted.iter().map(|p| Draft::plain(Section::News, Source::Warning(p.mark), Some(p.claim.clone()), self.warning_text(p, cx.sim), Some(p.author), Cause::Mark(p.mark))).collect();
        for (i, (notice, claim)) in self.notices(cx.sim, cx.soc, cx.board).into_iter().take(NEWS_MOST).enumerate() {
            let claim: Option<Claim> = claim;
            let text = phrase::notice(&notice, today, &names, self.seed ^ (i as u64) << 8);
            let cause = claim.as_ref().map_or(Cause::Snap, |c| Cause::Claim(Box::new(c.clone())));
            out.push(Draft::plain(Section::News, Source::Town(notice), claim, text, None, cause));
        }
        out.extend(self.request_drafts(cx.sim));
        out.extend(self.work_drafts(cx));
        out.extend(self.goods_drafts(cx.sim, cx.soc));
        out
    }

    /// Work: places short of a hand while a worker keeps away, and offers of help in hand.
    pub(super) fn work_drafts(&self, cx: &Ctx) -> Vec<Draft> {
        let world = cx.sim.world();
        let names = SpeechNames { world };
        let name = |p: PersonId| world::Namer::person(&names, p);
        let mut out = Vec::new();
        for &(who, place, until, mark) in &self.avoids {
            let now = cx.sim.now();
            let next = now.day() + u64::from(now.hour() >= 7);
            if cx.sim.farm_covered(who, place, next) { continue; }
            if world.person(who).work != place || !cx.sim.avoids(who, place) || out.iter().any(|d: &Draft| matches!(d.source, Source::Hands(p, _) if p == place)) {
                continue;
            }
            let other = world.people.iter().find(|p| p.work == place && p.id != who && !cx.sim.avoids(p.id, place)).map(|p| p.id);
            let claim = needs_help(other, place);
            let text = format!("Hands wanted at {}: {} keeps away until {}.", world::Namer::place(&names, place), name(who), phrase::coming((until + 1) as u32, now.day() as u32));
            out.push(Draft::plain(Section::Work, Source::Hands(place, who), Some(claim), text, other, Cause::Mark(mark)));
        }
        for (i, plans) in self.plans.iter().enumerate() {
            for p in plans {
                if let Intent::Offer { to, thing: Stuff::Help | Stuff::Work } = p.intent {
                    out.push(self.help_draft(PersonId(i as u32), to, p.mark, world));
                }
            }
        }
        out
    }

    /// Posts `who`'s request to have the boar killed, while the boar trouble is on; the request's id.
    pub fn raise_boar_request(&mut self, who: PersonId, coins: u16, cx: &mut Ctx) -> Option<u32> {
        let since = cx.sim.trouble()?.since as u32;
        let claim = incident_claim(incident::BOAR, hunt_place(cx.sim.world(), cx.board), since);
        // Who posts has seen what the boar did.
        cx.soc.minds.learn_held(who, Held { claim, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: cx.sim.now(), worn: 0 });
        let want = world::Gist::new("Kill").agent(Who::Someone).patient(Who::Beast(world::beast::BOAR)).mode(world::Stance::Wants(Who::Person(who)));
        self.post_request(who, Claim::from_gist(&want), coins, 0, cx);
        self.requests.iter().rev().find(|r| r.open() && r.backs(who) && r.want.gist().verb == "Kill").map(|r| r.id)
    }
}
