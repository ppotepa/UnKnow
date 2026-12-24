//! Walking: the schedule of slots, the routes taken and the facing of a walker.

use super::*;

pub(super) fn slot_index_at(routine: &[world::Slot], minute: u16) -> usize {
    let mut cur = routine.len() - 1;
    for (i, s) in routine.iter().enumerate() {
        if s.minute <= minute {
            cur = i;
        }
    }
    cur
}

impl Sim {
    /// The way a person has still to go: where they are, then the end of each stretch, as a level and a position in
    /// units (level 0 out of doors). Empty while they stand.
    pub fn route(&self, who: PersonId) -> Vec<(i8, i32, i32)> {
        let i = who.index();
        let Some(w) = self.walkers.get(i).and_then(|w| w.as_ref()) else { return Vec::new() };
        let b = &self.bodies[i];
        let on = w.path.iter().map(|&p| center(p)).map(|(x, y)| (0, x, y));
        std::iter::once((b.floor.level(), b.x, b.y)).chain(on).collect()
    }

    /// The station a person holds or walks to: the building's place, the level, the index into its `stations`.
    pub fn station_of(&self, _who: PersonId) -> Option<(PlaceId, i8, usize)> {
        None
    }

    pub(super) fn push(&mut self, time: u64, event: Event) {
        self.queue.insert((time, self.seq), event);
        self.seq += 1;
    }

    pub(super) fn schedule_slot(&mut self, who: u32, day: u64, idx: u32) {
        let routine = &self.world.people[who as usize].routine;
        let (day, idx) = if idx as usize >= routine.len() { (day + 1, 0) } else { (day, idx) };
        let minute = routine[idx as usize].minute as u64;
        let seed = self.world.params.seed;
        let off = draw_below(seed, stream::ROUTINE, who as u64, day * 1000 + idx as u64, 1, 2 * SLOT_JITTER as u32 + 1);
        let t = (day * GameTime::DAY + minute * 60) as i64 + off as i64 - SLOT_JITTER;
        let t = (t.max(0) as u64).max(self.now.0);
        self.push(t, Event::Slot { who, day, idx });
    }

    pub(super) fn run_due(&mut self) {
        while let Some((&key, _)) = self.queue.first_key_value() {
            if key.0 > self.now.0 {
                break;
            }
            let event = self.queue.remove(&key).expect("key was just seen");
            match event {
                Event::Slot { who, day, idx } => self.slot_starts(who, day, idx),
                Event::Contact => {
                    self.contact_pass();
                    self.push(self.now.0 + CONTACT_EVERY, Event::Contact);
                }
                Event::Mood => {
                    self.mood_pass();
                    self.push(self.now.0 + MOOD_EVERY, Event::Mood);
                }
                Event::Incident { n } => self.incident(n),
                Event::Strain { n } => self.strain_event(n),
                Event::Tidings { n } => self.tidings(n),
                Event::WorldDay { day } => {
                    self.world_mood = lerp_t(self.world_mood, self.mood, pct(2));
                    self.push((day + 1) * GameTime::DAY + 12 * GameTime::HOUR, Event::WorldDay { day: day + 1 });
                }
                Event::Trouble { day } => {
                    self.trouble_day(day);
                    self.push((day + 1) * GameTime::DAY + FARM_COUNT_AT, Event::Trouble { day: day + 1 });
                }
                Event::Relief { day } => {
                    self.relief();
                    self.push((day + 1) * GameTime::DAY + 20 * GameTime::HOUR, Event::Relief { day: day + 1 });
                }
                Event::Prowl { n } => self.prowl(n),
            }
        }
    }

    pub(super) fn slot_starts(&mut self, who: u32, day: u64, idx: u32) {
        let mut slot = self.world.people[who as usize].routine[idx as usize];
        if matches!(slot.activity, Activity::Social | Activity::Errand) {
            let t = self.evaluate(who as usize, self.now.0);
            if self.stays_in(t, who, day, idx) {
                slot.activity = Activity::Home;
                slot.place = self.world.people[who as usize].home;
            }
        }
        self.schedule_slot(who, day, idx + 1);
        if self.on_errand(who as usize, slot.activity) {
            return;
        }
        let slot = self.shun(who as usize, slot);
        self.bodies[who as usize].activity = slot.activity;
        let place = self.world.place(slot.place);
        let target = if place.indoor {
            place.entry
        } else {
            spot(&self.world, place, who, day * 1000 + idx as u64)
        };
        self.plan(who as usize, slot.place, target);
    }

    /// Hands the sim a changed terrain. The town keeps the editable `Terrain`
    /// and calls this after edits or regrowth with the same terrain it edited.
    /// The route cache is rebuilt, and every held path that crosses a chunk
    /// whose revision changed is re-planned to its destination before its next
    /// step; a walker left with no route stops where it stands. Without a
    /// change in revision nothing happens.
    pub fn set_terrain(&mut self, terrain: &world::terrain::Terrain) {
        if terrain == &self.terrain {
            return;
        }
        let old = std::mem::replace(&mut self.terrain, terrain.clone());
        self.world.map = terrain.map().clone();
        let side = self.world.map.size() as usize;
        self.wear.resize(side * side, 0);
        self.pathfinder.rebuild(&self.world.map);
        for i in 0..self.walkers.len() {
            let Some(w) = &self.walkers[i] else { continue };
            let path: Vec<Pos> = std::iter::once(w.from).chain(w.path.iter().copied()).collect();
            if self.terrain.still_valid(&old.stamp(&path)) {
                continue;
            }
            let (front, target) = (*w.path.front().expect("a walker always has a next tile"), *w.path.back().unwrap());
            match self.pathfinder.find(&self.world.map, front, target) {
                Some(rest) => {
                    let w = self.walkers[i].as_mut().unwrap();
                    w.path = std::iter::once(front).chain(rest).collect();
                }
                None => {
                    let w = self.walkers[i].take().unwrap();
                    let (cx, cy) = center(w.from);
                    let b = &mut self.bodies[i];
                    b.x = cx;
                    b.y = cy;
                    b.moving = false;
                }
            }
        }
    }

    pub(super) fn plan(&mut self, i: usize, place: PlaceId, target: Pos) {
        if self.defer_plan(i, place, target) {
            return;
        }
        if let Some(w) = &mut self.walkers[i] {
            let front = *w.path.front().expect("a walker always has a next tile");
            if let Some(rest) = self.pathfinder.find(&self.world.map, front, target) {
                w.path = std::iter::once(front).chain(rest).collect();
                w.place = place;
            }
            return;
        }
        let b = self.bodies[i];
        let start = tile_of(b.x, b.y);
        let Some(path) = self.pathfinder.find(&self.world.map, start, target) else { return };
        if path.is_empty() {
            self.arrive(i, place);
            return;
        }
        let first = path[0];
        if let Some(from) = self.at_place[i].take() {
            self.emit(Happening::Departed { who: PersonId(i as u32), place: from });
        }
        let b = &mut self.bodies[i];
        b.floor = Floor::Out;
        b.moving = true;
        b.facing = facing_of(first.x - start.x, first.y - start.y, b.facing);
        self.walkers[i] = Some(Walker { from: start, path: path.into(), progress: 0, place, face: None });
    }

    pub(super) fn arrive(&mut self, i: usize, place: PlaceId) {
        if self.at_place[i] != Some(place) {
            self.at_place[i] = Some(place);
            self.emit(Happening::Arrived { who: PersonId(i as u32), place });
        }
        let p = self.world.place(place);
        let b = &mut self.bodies[i];
        b.moving = false;
        if p.indoor {
            b.floor = Floor::In { place, level: 0 };
        }
    }

    /// Footfall (`C4`): a walker who enters open ground wears it by one; each midnight every
    /// tile's wear eases to seven eighths. The midnight is the only second that is a whole
    /// multiple of a day, and no span reaches it, so both stepping modes ease once a day.
    pub(super) fn step_walkers(&mut self, seconds: u32) {
        if self.now.0.is_multiple_of(GameTime::DAY) {
            for w in &mut self.wear {
                *w = (*w as u16 * 7 / 8) as u8;
            }
        }
        for i in 0..self.walkers.len() {
            if self.is_held(i) {
                continue;
            }
            let Some(mut w) = self.walkers[i].take() else { continue };
            w.progress += seconds;
            let step = if self.hurry[i] { HURRY_SECONDS } else { STEP_SECONDS };
            if w.progress >= step {
                w.from = w.path.pop_front().expect("a walker always has a next tile");
                self.tread(w.from);
                w.progress = 0;
            }
            let (cx, cy) = center(w.from);
            let b = &mut self.bodies[i];
            let Some(&next) = w.path.front() else {
                b.x = cx;
                b.y = cy;
                if let Some(p) = w.face {
                    let (px, py) = center(p);
                    b.facing = look_toward(px - cx, py - cy, b.facing);
                }
                self.arrive(i, w.place);
                continue;
            };
            let (dx, dy) = (next.x - w.from.x, next.y - w.from.y);
            let off = (256 * w.progress.min(step) / step) as i32;
            b.x = cx + dx * off;
            b.y = cy + dy * off;
            b.facing = facing_of(dx, dy, b.facing);
            b.moving = true;
            self.walkers[i] = Some(w);
        }
    }

    /// A walker has entered `p`: open ground (grass, tuft or dirt) wears by one, saturating.
    fn tread(&mut self, p: Pos) {
        let map = &self.world.map;
        if !map.contains(p) || !matches!(map.get(p), world::Tile::Grass | world::Tile::Tuft | world::Tile::Dirt) {
            return;
        }
        let i = (p.y * map.size() + p.x) as usize;
        self.wear[i] = self.wear[i].saturating_add(1);
    }
}

pub(super) fn look_toward(dx: i32, dy: i32, keep: Facing) -> Facing {
    if dx.abs() >= dy.abs() {
        facing_of(dx, 0, keep)
    } else {
        facing_of(0, dy, keep)
    }
}

pub(super) fn facing_of(dx: i32, dy: i32, keep: Facing) -> Facing {
    match (dx.signum(), dy.signum()) {
        (0, 1) => Facing::Down,
        (0, -1) => Facing::Up,
        (-1, 0) => Facing::Left,
        (1, 0) => Facing::Right,
        _ => keep,
    }
}
