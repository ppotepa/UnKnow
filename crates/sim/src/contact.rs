//! Contact between people: who meets whom, what spreads, who keeps away, and a shock.

use world::built::UNIT;

use super::*;

/// Somebody in a building: the place, the level and the position.
type Within = (PlaceId, i8, i32, i32);

pub(super) fn dist2(ax: i32, ay: i32, bx: i32, by: i32) -> i64 {
    let dx = (ax - bx) as i64;
    let dy = (ay - by) as i64;
    dx * dx + dy * dy
}

impl Sim {
    /// True when the person is suspicious enough to keep away from the stranger.
    pub fn wary_of_stranger(&self, who: PersonId) -> bool {
        self.tension(who).suspicion > pct(40)
    }

    /// Something happens at a tile. Nearby people are hit harder than distant ones.
    pub fn shock(&mut self, kind: ShockKind, at: Pos, strength: Unit) {
        self.settle_all();
        self.forget();
        let id = self.next_id;
        self.next_id += 1;
        self.last_incident_day = Some(self.now.day());
        self.recs.push(Rec { id, kind, strength, time: self.now.0 });
        self.emit(Happening::Shock { kind, at, strength, incident: id });
        let (ax, ay) = center(at);
        let r2 = (SHOCK_RADIUS as i64 * UNIT as i64) * (SHOCK_RADIUS as i64 * UNIT as i64);
        for i in 0..self.bodies.len() {
            let b = self.bodies[i];
            if b.inside().is_some() && b.activity == Activity::Sleep {
                continue;
            }
            let d2 = dist2(b.x, b.y, ax, ay);
            if d2 > r2 {
                continue;
            }
            let falloff = Unit((((r2 - d2) * 65535) / r2) as u16);
            let neuro = self.world.people[i].temperament.neuroticism;
            let gain = strength.mul(falloff).mul(pct(40).lerp(Unit::ONE, neuro)).mul(self.habit(i));
            self.known[i].push((id, self.now.0));
            self.jolt(i, kind, gain);
            self.emit(Happening::Hit { who: PersonId(i as u32), kind, gain });
            if gain >= pct(25) {
                for k in 0..self.member_of[i].len() {
                    let g = self.member_of[i][k];
                    let gm = &mut self.group_moods[g];
                    let part = match kind {
                        ShockKind::Fright => &mut gm.anxiety,
                        ShockKind::Insult => &mut gm.irritability,
                        ShockKind::Theft => &mut gm.suspicion,
                    };
                    *part = Unit(part.0.saturating_add(gain.mul(pct(10)).0).min(MOOD_CAP));
                }
                self.emit(Happening::Startle { who: PersonId(i as u32) });
            }
        }
        let share = strength.mul(pct(SHARE));
        let m = &mut self.mood;
        let add = |v: Unit, by: Unit| Unit(v.0.saturating_add(by.mul(v.complement()).0).min(MOOD_CAP));
        m.anxiety = add(m.anxiety, share.mul(pct(40)));
        match kind {
            ShockKind::Fright => m.anxiety = add(m.anxiety, share),
            ShockKind::Insult => m.irritability = add(m.irritability, share),
            ShockKind::Theft => m.suspicion = add(m.suspicion, share),
        }
    }

    /// Whether two people are near enough to deal with each other: two tiles apart, and together.
    pub(super) fn near(&self, i: usize, j: usize) -> bool {
        self.meet(i, j, 2 * UNIT)
    }

    /// Whether two people are together, at most `reach` units apart.
    pub(super) fn meet(&self, i: usize, j: usize, reach: i32) -> bool {
        self.meet_past(i, j, reach, self.indoors())
    }

    /// As `meet`; `stands` are those who may hold a door open.
    fn meet_past(&self, i: usize, j: usize, reach: i32, stands: impl Iterator<Item = Within> + Clone) -> bool {
        let (a, b) = (&self.bodies[i], &self.bodies[j]);
        self.together((a.floor, a.x, a.y), (b.floor, b.x, b.y), reach, stands)
    }

    /// Whether a person and the player are together, at most `reach` units apart.
    pub fn by_the_player(&self, who: PersonId, reach: i32) -> bool {
        let b = &self.bodies[who.index()];
        self.player.is_some_and(|(x, y, floor)| self.together((b.floor, b.x, b.y), (floor, x, y), reach, self.indoors()))
    }

    /// Everybody who is in a building, the player too.
    fn indoors(&self) -> impl Iterator<Item = Within> + Clone + '_ {
        let player = self.player.iter().map(|&(x, y, floor)| (floor, x, y));
        let about = self.bodies.iter().map(|b| (b.floor, b.x, b.y)).chain(player);
        about.filter_map(|(floor, x, y)| Some((floor.place()?, floor.level(), x, y)))
    }

    /// Those of `indoors` who stand in a doorway: nobody else holds a door open. Nobody comes or goes in a contact
    /// pass, so it gathers them once.
    fn in_doorways(&self) -> Vec<Within> {
        let doorway = |&(place, level, x, y): &Within| self.world.built[self.building_at(place)].level(level).is_some_and(|l| l.doorway_at(x, y).is_some());
        self.indoors().filter(doorway).collect()
    }

    /// Out of doors two are together when they are near. In a building they are on one level and see each other: in
    /// one room, or through a doorway that stands open.
    fn together(&self, a: (Floor, i32, i32), b: (Floor, i32, i32), reach: i32, stands: impl Iterator<Item = Within> + Clone) -> bool {
        if a.0 != b.0 || dist2(a.1, a.2, b.1, b.2) > reach as i64 * reach as i64 {
            return false;
        }
        let Floor::In { place, level } = a.0 else { return true };
        // who stands in a doorway of the building holds its door open
        let inside = stands.filter(move |s| s.0 == place).map(|(_, level, x, y)| (level, x, y));
        self.world.built[self.building_at(place)].in_sight((level, a.1, a.2), (level, b.1, b.2), inside)
    }

    pub(super) fn contact_pass(&mut self) {
        self.settle_all();
        if !self.contact_on {
            return;
        }
        self.forget();
        let now = self.now.0;
        let seed = self.world.params.seed;
        let n = self.bodies.len();
        let doors = self.in_doorways();
        for i in 0..n {
            for j in i + 1..n {
                if !self.meet_past(i, j, 2 * UNIT, doors.iter().copied()) {
                    continue;
                }
                let (ti, tj) = (self.tension[i], self.tension[j]);
                let (pi, pj) = (self.world.people[i].temperament, self.world.people[j].temperament);
                let step_i = pct(4).lerp(pct(12), pj.sociability);
                let step_j = pct(4).lerp(pct(12), pi.sociability);
                self.tension[i] = lerp_t(ti, tj, step_i);
                self.tension[j] = lerp_t(tj, ti, step_j);
                let key = (i as u32, j as u32);
                if self.bodies[i].activity == Activity::Sleep || self.bodies[j].activity == Activity::Sleep {
                    continue;
                }
                self.gossip(i, j, now);
                if self.last_talk.get(&key).is_some_and(|&t| now - t < GameTime::HOUR) {
                    continue;
                }
                let (a, b) = (PersonId(i as u32), PersonId(j as u32));
                let q = ti.irritability.mul(tj.irritability);
                let quarrel = q.mul(q).mul(pct(50));
                let talk = mean2(pi.sociability, pj.sociability).mul(pct(3));
                let rested = |s: &Sim, k: usize| s.last_quarrel[k] == 0 || now - s.last_quarrel[k] >= 3 * GameTime::HOUR;
                if rested(self, i) && rested(self, j) && chance(seed, stream::TALK, i as u64, j as u64, now * 2, quarrel) {
                    self.last_quarrel[i] = now;
                    self.last_quarrel[j] = now;
                    for k in [i, j] {
                        let t = &mut self.tension[k];
                        let room = t.irritability.complement();
                        t.irritability = t.irritability.saturating_add(pct(1).mul(room));
                    }
                    self.bystanders(i, j, &doors);
                    let m = &mut self.mood;
                    m.irritability = Unit(m.irritability.0.saturating_add(Unit(131).mul(m.irritability.complement()).0).min(MOOD_CAP));
                    self.last_talk.insert(key, now);
                    self.emit(Happening::Talk { a, b, heated: true });
                } else if chance(seed, stream::TALK, i as u64, j as u64, now * 2 + 1, talk) {
                    if pi.warmth >= Unit::HALF && pj.warmth >= Unit::HALF {
                        for k in [i, j] {
                            self.relieve(k, pct(2));
                        }
                    }
                    self.last_talk.insert(key, now);
                    self.emit(Happening::Talk { a, b, heated: false });
                }
            }
        }
        if let Some((px, py, _)) = self.player {
            let away = tile_of(px, py);
            for i in 0..n {
                let b = self.bodies[i];
                if b.floor == Floor::Out && !b.moving && self.tension[i].suspicion > pct(40) && self.by_the_player(PersonId(i as u32), 2 * UNIT) {
                    self.keep_away(i, away);
                }
                // out of doors only: who serves the player over a counter cannot step away and grows no warier for it
                if self.bodies[i].floor == Floor::Out && self.by_the_player(PersonId(i as u32), 3 * UNIT) {
                    let open = self.world.people[i].temperament.openness;
                    // A calm town shrugs at a stranger and a troubled one does not: the
                    // effect is nothing at a mood of 20% and full from 45%. Without this
                    // everyone near the player turned wary in every town alike.
                    let above = (self.mood.level().0 as u32).saturating_sub(pct(20).0 as u32);
                    let span = pct(25).0 as u32;
                    let share = Unit((above.min(span) * 65535 / span) as u16);
                    let gain = pct(3).mul(open.complement()).mul(share);
                    let t = &mut self.tension[i];
                    t.suspicion = t.suspicion.saturating_add(gain);
                }
            }
        }
    }
}

impl Sim {
    /// People near a quarrel, other than the pair, grow a little anxious.
    fn bystanders(&mut self, i: usize, j: usize, doors: &[Within]) {
        for k in 0..self.bodies.len() {
            if k == i || k == j {
                continue;
            }
            if self.meet_past(k, i, 3 * UNIT, doors.iter().copied()) {
                let t = &mut self.tension[k];
                t.anxiety = t.anxiety.saturating_add(Unit(328));
            }
        }
    }

    /// In a contact, someone who knows an incident may tell someone who does not.
    pub(super) fn gossip(&mut self, i: usize, j: usize, now: u64) {
        let seed = self.world.params.seed;
        for (from, to) in [(i, j), (j, i)] {
            let Some(&(id, _)) = self.known[from].iter().rev().find(|(id, _)| !self.known[to].iter().any(|(o, _)| o == id)) else {
                continue;
            };
            let Some(rec) = self.recs.iter().find(|r| r.id == id).copied() else { continue };
            if !chance(seed, stream::TALK, i as u64, j as u64, now + (1 << 40), Unit::HALF) {
                return;
            }
            let neuro = self.world.people[to].temperament.neuroticism;
            let gain = rec.strength.mul(pct(40)).mul(pct(40).lerp(Unit::ONE, neuro)).mul(self.habit(to));
            self.known[to].push((id, now));
            self.jolt(to, rec.kind, gain);
            self.emit(Happening::News { from: PersonId(from as u32), to: PersonId(to as u32), incident: id });
            return;
        }
    }

    /// Steps away from the player to a free tile 3 or 4 tiles off, facing the player.
    pub(super) fn keep_away(&mut self, i: usize, player: Pos) {
        let Some(place) = self.world.places.iter().find(|p| !p.indoor).map(|p| p.id) else { return };
        let b = self.bodies[i];
        let here = tile_of(b.x, b.y);
        let mut best: Option<(u32, Pos)> = None;
        for dy in -4..=4i32 {
            for dx in -4..=4i32 {
                let c = dx.abs().max(dy.abs());
                if !(3..=4).contains(&c) {
                    continue;
                }
                let p = Pos::new(player.x + dx, player.y + dy);
                if !self.world.map.walkable(p) {
                    continue;
                }
                let taken = (0..self.bodies.len()).any(|k| k != i && self.bodies[k].inside().is_none() && tile_of(self.bodies[k].x, self.bodies[k].y) == p);
                if taken {
                    continue;
                }
                let d = here.steps_to(p);
                if best.is_none_or(|(bd, _)| d < bd) && self.pathfinder.find(&self.world.map, here, p).is_some() {
                    best = Some((d, p));
                }
            }
        }
        if let Some((_, target)) = best {
            self.plan(i, place, spots::Aim::Tile(target));
            if let Some(w) = &mut self.walkers[i] {
                w.face = Some(player);
            }
        }
    }
}
