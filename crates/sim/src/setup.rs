//! Making a `Sim` and the hash of what it will do next.

use super::*;

impl Sim {
    /// Starts at 06:00 on day [`START_DAY`] with everybody where their routine puts them.
    pub fn new(world: World) -> Sim {
        Sim::starting(world, START_DAY)
    }

    /// `new` on another day of the calendar.
    pub fn starting(world: World, first: u64) -> Sim {
        let start = first * GameTime::DAY + 6 * GameTime::HOUR;
        let n = world.people.len();
        let mut bodies = Vec::with_capacity(n);
        let mut at_place = Vec::with_capacity(n);
        for person in &world.people {
            assert!(!person.routine.is_empty(), "person {}, at home in place {}, has no routine", person.id.0, person.home.0);
            let idx = slot_index_at(&person.routine, 360);
            let slot = person.routine[idx];
            let place = world.place(slot.place);
            // who is in a building starts before its door and is put inside below
            let before = |id| world.building(id).unwrap_or_else(|| panic!("no building stands on the indoor place {}", id.0)).step;
            let (x, y) = center(if place.indoor { before(place.id) } else { path::spot(&world, place, person.id.0, idx as u64) });
            at_place.push(Some(place.id));
            bodies.push(Body { x, y, facing: Facing::Down, floor: Floor::Out, moving: false, activity: slot.activity });
        }
        let mut mean_rest = Tension::ZERO;
        let seed = world.params.seed;
        if n > 0 {
            let sum = |f: fn(&Tension) -> Unit| {
                (world.people.iter().map(|p| f(&p.rest).0 as u64).sum::<u64>() / n as u64) as u16
            };
            mean_rest = Tension {
                anxiety: Unit(sum(|t| t.anxiety)),
                irritability: Unit(sum(|t| t.irritability)),
                suspicion: Unit(sum(|t| t.suspicion)),
            };
        }
        // Lasting strain: calm, uneasy or troubled.
        let pts = |p: u32| Unit((p * 655) as u16);
        let mut strain = Tension::ZERO;
        match draw_below(seed, stream::AFFECT, 9000, 0, 0, 3) {
            0 => {
                for part in 0..3 {
                    *part_of(&mut strain, part) = pts(draw_below(seed, stream::AFFECT, 9000, 6 + part as u64, 0, 6));
                }
            }
            1 => {
                for part in 0..3 {
                    *part_of(&mut strain, part) = pts(draw_below(seed, stream::AFFECT, 9000, 6 + part as u64, 0, 6));
                }
                let part = draw_below(seed, stream::AFFECT, 9000, 1, 0, 3);
                *part_of(&mut strain, part) = pts(10 + draw_below(seed, stream::AFFECT, 9000, 2, 0, 11));
            }
            _ => {
                for part in 0..3 {
                    *part_of(&mut strain, part) = pts(draw_below(seed, stream::AFFECT, 9000, 6 + part as u64, 0, 6));
                }
                let part = draw_below(seed, stream::AFFECT, 9000, 1, 0, 3);
                *part_of(&mut strain, part) = pts(20 + draw_below(seed, stream::AFFECT, 9000, 2, 0, 16));
                if draw_below(seed, stream::AFFECT, 9000, 3, 0, 2) == 1 {
                    let other = (part + 1 + draw_below(seed, stream::AFFECT, 9000, 4, 0, 2)) % 3;
                    *part_of(&mut strain, other) = pts(20 + draw_below(seed, stream::AFFECT, 9000, 5, 0, 16));
                }
            }
        }
        let mood = add_capped(mean_rest, strain);
        let mut groups = Vec::new();
        for (kind, pick) in [(GroupKind::Household, true), (GroupKind::Crew, false)] {
            for place in &world.places {
                let members: Vec<PersonId> = world
                    .people
                    .iter()
                    .filter(|p| (if pick { p.home } else { p.work }) == place.id)
                    .map(|p| p.id)
                    .collect();
                if members.len() >= 2 {
                    groups.push(Group { id: GroupId(groups.len() as u32), kind, place: place.id, members });
                }
            }
        }
        let mut member_of = vec![Vec::new(); n];
        for (g, group) in groups.iter().enumerate() {
            for m in &group.members {
                member_of[m.index()].push(g);
            }
        }
        let mut world_mood = Tension::ZERO;
        for part in 0..3 {
            *part_of(&mut world_mood, part) = pts(10 + draw_below(seed, stream::AFFECT, 9500, part as u64, 0, 26));
        }
        let side = world.map.size() as usize;
        let mut floors: Vec<_> = world.built.iter().map(|b| floors::Floors::new(b, world.params.tile_cm as i32)).collect();
        let mut sim = Sim {
            wear: vec![0; side * side],
            doors: Default::default(),
            #[cfg(test)]
            asked_doors: Default::default(),
            world_hash: digest::world_hash(&world),
            pathfinder: Pathfinder::new(&world.map),
            terrain: world::terrain::Terrain::new(world.map.clone()),
            groups,
            group_moods: Vec::new(),
            member_of,
            world_mood,
            tidings_on: true,
            contact_on: true,
            trouble: world.lair.map(|lair| Trouble {
                kind: TroubleKind::Boar,
                lair,
                since: first,
                severity: 1 + draw_below(seed, stream::AFFECT, 9100, 0, 0, 3) as u8,
            }),
            stores: STORES_START + draw_below(seed, stream::AFFECT, 9100, 1, 0, 41) as u16,
            recovering: 0,
            tension: world.people.iter().map(|p| lerp_t(p.rest, mood, pct(50))).collect(),
            mean_rest,
            recs: Vec::new(),
            known: vec![Vec::new(); n],
            next_id: 0,
            last_incident_day: None,
            incidents_on: true,
            hurry: vec![false; n],
            errands: vec![None; n],
            avoided: vec![Vec::new(); n],
            farm_coverage: BTreeSet::new(),
            last_attack: None,
            holds: Vec::new(),
            strain,
            strain_on: true,
            stamp: vec![start; n],
            walkers: vec![None; n],
            spots: vec![None; n],
            beds: spots::beds(&world, &mut floors),
            floors,
            bodies,
            mood,
            now: GameTime(start),
            first_day: first,
            queue: BTreeMap::new(),
            seq: 0,
            last_talk: BTreeMap::new(),
            last_quarrel: vec![0; n],
            player: None,
            out: Vec::new(),
            at_place,
            world,
        };
        for i in 0..n {
            let slot = sim.world.people[i].routine[slot_index_at(&sim.world.people[i].routine, 360)];
            if sim.world.place(slot.place).indoor {
                let aim = spots::Aim::Do { activity: slot.activity, salt: slot_index_at(&sim.world.people[i].routine, 360) as u64 };
                sim.spots[i] = sim.choose(i, None, slot.place, aim);
                sim.stand(i, slot.place);
            }
        }
        if let Some(t) = sim.trouble {
            sim.emit(Happening::TroubleBegan { kind: t.kind, lair: t.lair, severity: t.severity });
        }
        sim.group_moods = (0..sim.groups.len()).map(|g| sim.group_mean(g)).collect();
        sim.push(start + CONTACT_EVERY, Event::Contact);
        sim.schedule_tidings(0);
        sim.push(first * GameTime::DAY + 12 * GameTime::HOUR, Event::WorldDay { day: first });
        sim.push(start + MOOD_EVERY, Event::Mood);
        if sim.world.lair.is_some() {
            sim.push(first * GameTime::DAY + FARM_COUNT_AT, Event::Trouble { day: first });
            sim.push(start + errand::PROWL_EVERY, Event::Prowl { n: 0 });
        }
        sim.schedule_incident(0);
        sim.schedule_strain(0);
        sim.push(first * GameTime::DAY + 20 * GameTime::HOUR, Event::Relief { day: first });
        for who in 0..n {
            let routine = &sim.world.people[who].routine;
            let mut next = None;
            'find: for day in first..first + 2 {
                for (idx, s) in routine.iter().enumerate() {
                    if day * GameTime::DAY + s.minute as u64 * 60 > start {
                        next = Some((day, idx));
                        break 'find;
                    }
                }
            }
            let (day, idx) = next.unwrap_or((first + 1, 0));
            sim.schedule_slot(who as u32, day, idx as u32);
        }
        sim
    }

    /// Version 4 of the simulation domain digest. Pending output is excluded
    /// so draining it for logging does not change domain state; compare
    /// `pending_hash` separately when checking an undrained transition.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.bytes(b"sim-domain").u32(4).u64(self.world_hash).u64(self.now.0).u64(self.seq).u64(self.bodies.len() as u64);
        for (i, b) in self.bodies.iter().enumerate() {
            h.i32(b.x).i32(b.y).u8(b.facing as u8).u8(b.moving as u8).u8(b.activity as u8);
            hash_floor(&mut h, b.floor);
            match &self.walkers[i] {
                None => {
                    h.u8(0);
                }
                Some(w) => {
                    h.u8(1).u32(w.progress).u32(w.place.0);
                    h.u64(w.path.len() as u64).u8(w.face.is_some() as u8);
                    if let Some(face) = w.face { hash_pos(&mut h, face); }
                    w.from.hash_into(&mut h);
                    for leg in &w.path {
                        leg.to.hash_into(&mut h);
                        h.i32(leg.long);
                    }
                }
            }
            h.u8(self.spots[i].is_some() as u8);
            if let Some(s) = &self.spots[i] { s.hash_into(&mut h); }
            let t = self.tension[i];
            h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0).u64(self.stamp[i]);
            h.u8(self.hurry[i] as u8).u8(self.at_place[i].is_some() as u8).u32(self.at_place[i].map_or(0, |p| p.0));
        }
        h.u64(self.wear.len() as u64);
        for &w in &self.wear {
            h.u8(w);
        }
        h.u16(self.mean_rest.anxiety.0).u16(self.mean_rest.irritability.0).u16(self.mean_rest.suspicion.0);
        h.u8(self.last_incident_day.is_some() as u8).u64(self.last_incident_day.unwrap_or(0));
        h.u64(self.recs.len() as u64);
        for r in &self.recs { h.u64(r.id).u8(r.kind as u8).u16(r.strength.0).u64(r.time); }
        h.u64(self.next_id).u8(self.incidents_on as u8).u8(self.strain_on as u8);
        h.u16(self.strain.anxiety.0).u16(self.strain.irritability.0).u16(self.strain.suspicion.0);
        h.u64(self.known.len() as u64);
        for k in &self.known {
            h.u64(k.len() as u64);
            for (a, t) in k {
                h.u64(*a).u64(*t);
            }
        }
        h.u8(self.tidings_on as u8).u8(self.contact_on as u8);
        if self.first_day != START_DAY { h.u8(0xD1).u64(self.first_day); }
        h.u16(self.stores).u8(self.recovering);
        match self.trouble {
            Some(t) => h.u8(1 + t.kind as u8).i32(t.lair.x).i32(t.lair.y).u64(t.since).u8(t.severity),
            None => h.u8(0),
        };
        h.u64(self.groups.len() as u64);
        for g in &self.groups {
            h.u32(g.id.0).u8(g.kind as u8).u32(g.place.0).u64(g.members.len() as u64);
            for m in &g.members { h.u32(m.0); }
        }
        h.u64(self.member_of.len() as u64);
        for groups in &self.member_of {
            h.u64(groups.len() as u64);
            for &g in groups { h.u64(g as u64); }
        }
        h.u64(self.group_moods.len() as u64);
        for t in self.group_moods.iter().chain(std::iter::once(&self.world_mood)) {
            h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0);
        }
        h.u16(self.mood.anxiety.0).u16(self.mood.irritability.0).u16(self.mood.suspicion.0);
        h.u64(self.queue.len() as u64);
        for ((t, s), e) in &self.queue {
            h.u64(*t).u64(*s);
            match e {
                Event::Slot { who, day, idx } => h.u8(1).u32(*who).u64(*day).u32(*idx),
                Event::Contact => h.u8(2),
                Event::Mood => h.u8(3),
                Event::Incident { n } => h.u8(4).u64(*n),
                Event::Relief { day } => h.u8(5).u64(*day),
                Event::Strain { n } => h.u8(6).u64(*n),
                Event::Tidings { n } => h.u8(7).u64(*n),
                Event::WorldDay { day } => h.u8(8).u64(*day),
                Event::Trouble { day } => h.u8(9).u64(*day),
                Event::Prowl { n } => h.u8(10).u64(*n),
            };
        }
        h.u64(self.last_quarrel.len() as u64);
        for t in &self.last_quarrel {
            h.u64(*t);
        }
        h.u64(self.last_talk.len() as u64);
        for ((a, b), t) in &self.last_talk {
            h.u32(*a).u32(*b).u64(*t);
        }
        h.u8(self.player.is_some() as u8);
        if let Some((x, y, floor)) = self.player {
            h.i32(x).i32(y);
            hash_floor(&mut h, floor);
        }
        self.hash_errands(&mut h);
        self.hash_holds(&mut h);
        self.doors.hash_into(&mut h);
        h.finish()
    }
}
