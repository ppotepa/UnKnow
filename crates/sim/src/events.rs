//! Events of the town: incidents, strains, tidings and the trouble.

use super::*;

impl Sim {
    /// Switches tidings from afar on or off.
    pub fn set_tidings(&mut self, on: bool) {
        self.tidings_on = on;
    }

    /// The town's trouble, if it has one: a boar that ruins the fields. While
    /// it lasts the fields see an incident on most days, the stores shrink by
    /// 2 plus its severity each day, and the strain rises.
    pub fn trouble(&self) -> Option<Trouble> {
        self.trouble
    }

    /// Starts the boar trouble at `lair`; false while a trouble is already on.
    pub fn begin_trouble(&mut self, lair: Pos, severity: u8) -> bool {
        if self.trouble.is_some() {
            return false;
        }
        let severity = severity.clamp(1, 3);
        self.trouble = Some(Trouble { kind: TroubleKind::Boar, lair, since: self.now.day(), severity });
        self.recovering = 0;
        self.emit(Happening::TroubleBegan { kind: TroubleKind::Boar, lair, severity });
        self.emit(Happening::Strain { rising: true });
        true
    }

    /// Ends the trouble. Strain then falls over the following days.
    pub fn end_trouble(&mut self) {
        if let Some(t) = self.trouble.take() {
            self.recovering = RECOVERY_DAYS;
            self.emit(Happening::TroubleEnded { kind: t.kind });
            self.emit(Happening::Strain { rising: false });
        }
    }
}

/// How many steps from the tile of an incident a person outdoors still counts as at hand (the town's deeds use the same reach).
const AT_HAND: u32 = 8;

impl Sim {
    /// Queues the next spontaneous incident. The busier the mood, the sooner.
    pub(super) fn schedule_incident(&mut self, n: u64) {
        let seed = self.world.params.seed;
        let level = self.mood.level().0 as i64;
        let (lo, hi) = (pct(20).0 as i64, pct(60).0 as i64);
        let t = (level.clamp(lo, hi) - lo) * 1000 / (hi - lo);
        let mean = (48 * 3600 - t * (36 * 3600) / 1000) as u64;
        let gap = mean / 2 + draw_below(seed, stream::AFFECT, n, 1, 1, mean as u32) as u64;
        self.push(self.now.0 + gap, Event::Incident { n: n + 1 });
    }

    pub(super) fn incident(&mut self, n: u64) {
        let seed = self.world.params.seed;
        if !self.incidents_on {
            self.schedule_incident(n);
            return;
        }
        let outdoors: Vec<usize> = (0..self.bodies.len()).filter(|&i| self.bodies[i].inside().is_none()).collect();
        if outdoors.is_empty() {
            self.push(self.now.0 + 1800, Event::Incident { n });
            return;
        }
        let who = outdoors[draw_below(seed, stream::AFFECT, n, 2, 1, outdoors.len() as u32) as usize];
        let w = |v: Unit| 200 + (v.mul(v).0 as u32) * 800 / 65535;
        let m = self.mood;
        let here = tile_of(self.bodies[who].x, self.bodies[who].y);
        // An insult takes two: with nobody else awake under a roof or a few steps away, tempers have no one to be lost at.
        let company = (0..self.bodies.len()).any(|i| {
            let b = &self.bodies[i];
            i != who && b.activity != Activity::Sleep && (b.inside().is_some() || tile_of(b.x, b.y).steps_to(here) <= AT_HAND)
        });
        let ws = [w(m.anxiety), if company { w(m.irritability) } else { 0 }, w(m.suspicion)];
        let mut pick = draw_below(seed, stream::AFFECT, n, 3, 1, ws.iter().sum());
        let mut k = 0;
        while k < 2 && pick >= ws[k] {
            pick -= ws[k];
            k += 1;
        }
        let kind = [ShockKind::Fright, ShockKind::Insult, ShockKind::Theft][k];
        let strength = pct(40).lerp(pct(90), kernel::draw_unit(seed, stream::AFFECT, n, 4, 1));
        let b = self.bodies[who];
        let at = tile_of(b.x, b.y);
        self.emit(Happening::Incident { kind, at });
        self.shock(kind, at, strength);
        self.schedule_incident(n);
    }

    /// Whether a person stays home for a social or errand slot: a chance that grows with tension and mood.
    pub(super) fn stays_in(&self, t: Tension, who: u32, day: u64, idx: u32) -> bool {
        let top = t.anxiety.max(t.suspicion).0 as i64;
        let level = self.mood.level().0 as i64;
        let p = 2 * (top - pct(15).0 as i64) + 3 * (level - pct(20).0 as i64) / 2;
        let p = p.clamp(0, pct(90).0 as i64) as u16;
        chance(self.world.params.seed, stream::AFFECT, who as u64, day * 1000 + idx as u64, 77, Unit(p))
    }

    /// Queues the next strain event, 6 to 14 days away.
    pub(super) fn schedule_strain(&mut self, n: u64) {
        let seed = self.world.params.seed;
        let gap = 6 * GameTime::DAY + draw_below(seed, stream::AFFECT, n, 20, 2, (8 * GameTime::DAY) as u32) as u64;
        self.push(self.now.0 + gap, Event::Strain { n: n + 1 });
    }

    /// Queues the next tidings from afar, 10 to 20 days away.
    pub(super) fn schedule_tidings(&mut self, n: u64) {
        let seed = self.world.params.seed;
        let gap = 10 * GameTime::DAY + draw_below(seed, stream::AFFECT, n, 40, 3, (10 * GameTime::DAY) as u32) as u64;
        self.push(self.now.0 + gap, Event::Tidings { n: n + 1 });
    }

    /// News from outside moves one part of the world mood.
    pub(super) fn tidings(&mut self, n: u64) {
        let seed = self.world.params.seed;
        if self.tidings_on {
            let part = draw_below(seed, stream::AFFECT, n, 41, 3, 3);
            let rising = draw_below(seed, stream::AFFECT, n, 42, 3, 2) == 0;
            let by = ((5 + draw_below(seed, stream::AFFECT, n, 43, 3, 11)) * 655) as u16;
            let p = part_of(&mut self.world_mood, part);
            *p = Unit(if rising { p.0.saturating_add(by) } else { p.0.saturating_sub(by) }.clamp(pct(3).0, pct(80).0));
            self.emit(Happening::Tidings { rising });
        }
        self.schedule_tidings(n);
    }

    /// A lasting trouble starts or ends.
    pub(super) fn strain_event(&mut self, n: u64) {
        let seed = self.world.params.seed;
        if self.strain_on {
            let s = self.strain;
            let rising = s.level() <= pct(30) && draw_below(seed, stream::AFFECT, n, 21, 2, 2) == 0;
            let mut strain = s;
            if rising {
                let part = draw_below(seed, stream::AFFECT, n, 22, 2, 3);
                let by = 10 + draw_below(seed, stream::AFFECT, n, 23, 2, 16);
                let p = match part {
                    0 => &mut strain.anxiety,
                    1 => &mut strain.irritability,
                    _ => &mut strain.suspicion,
                };
                *p = Unit(p.0.saturating_add((by * 655) as u16).min(pct(40).0));
            } else {
                let big = strain.anxiety.max(strain.irritability).max(strain.suspicion);
                let p = if strain.anxiety == big {
                    &mut strain.anxiety
                } else if strain.irritability == big {
                    &mut strain.irritability
                } else {
                    &mut strain.suspicion
                };
                *p = Unit(p.0 / 2);
            }
            self.strain = strain;
            self.emit(Happening::Strain { rising });
        }
        self.schedule_strain(n);
    }

    /// One morning of the town's trouble and stores. Stores shrink while the
    /// boar is about (2 plus severity a day) and regrow by 2 otherwise, up to
    /// 160. Strain rises by `severity * 0.9%` of anxiety and a third of that of
    /// irritability each day of trouble, never past 45%; after the trouble ends
    /// each part falls by a sixth, at least 0.3%, for 14 days. Stores under 60
    /// add 0.5% anxiety and 0.3% irritability; stores of 150 or more take 0.2%
    /// off every part. On most days (7 in 10) the boar strikes a field.
    pub(super) fn trouble_day(&mut self, day: u64) {
        let seed = self.world.params.seed;
        let raise = |v: Unit, by: u32| Unit((v.0 as u32 + by).min(TROUBLE_CAP as u32).max(v.0 as u32) as u16);
        let mut strain = self.strain;
        let stores_before = self.stores;
        let why = if self.trouble.is_some() { StoresWhy::Trouble } else { StoresWhy::Regrowth };
        match self.trouble {
            Some(t) => {
                self.stores = self.stores.saturating_sub(2 + t.severity as u16);
                strain.anxiety = raise(strain.anxiety, 600 * t.severity as u32);
                strain.irritability = raise(strain.irritability, 200 * t.severity as u32);
            }
            None => {
                if self.stores < STORES_NORMAL {
                    self.stores = (self.stores + 2).min(STORES_NORMAL);
                }
                if self.recovering > 0 {
                    self.recovering -= 1;
                    let fall = |v: Unit| Unit(v.0 - (v.0 / 6).max(200).min(v.0));
                    strain = Tension { anxiety: fall(strain.anxiety), irritability: fall(strain.irritability), suspicion: fall(strain.suspicion) };
                }
            }
        }
        self.moved_stores(stores_before, why);
        self.unworked(day);
        if self.stores < STORES_LOW {
            strain.anxiety = raise(strain.anxiety, 330);
            strain.irritability = raise(strain.irritability, 200);
        } else if self.stores >= STORES_FULL {
            let ease = |v: Unit| v.saturating_sub(Unit(131));
            strain = Tension { anxiety: ease(strain.anxiety), irritability: ease(strain.irritability), suspicion: ease(strain.suspicion) };
        }
        self.strain = strain;
        if let Some(t) = self.trouble {
            let strikes = draw_below(seed, stream::AFFECT, 9101, day, 0, 10) < 7;
            let farms: Vec<usize> = (0..self.world.places.len()).filter(|&k| self.world.places[k].kind == world::PlaceKind::Farm).collect();
            if strikes && self.incidents_on && !farms.is_empty() {
                let farm = &self.world.places[farms[draw_below(seed, stream::AFFECT, 9101, day, 1, farms.len() as u32) as usize]];
                let at = Pos::new(
                    farm.corner.x + draw_below(seed, stream::AFFECT, 9101, day, 2, farm.width as u32) as i32,
                    farm.corner.y + draw_below(seed, stream::AFFECT, 9101, day, 3, farm.height as u32) as i32,
                );
                let strength = pct(30 + 10 * t.severity).lerp(pct(60 + 10 * t.severity), kernel::draw_unit(seed, stream::AFFECT, 9101, day, 4));
                self.emit(Happening::Incident { kind: ShockKind::Fright, at });
                self.shock(ShockKind::Fright, at, strength);
            }
        }
    }

    /// Drops incidents and knowledge older than the memory.
    pub(super) fn forget(&mut self) {
        let now = self.now.0;
        self.recs.retain(|r| r.time + MEMORY > now);
        for k in &mut self.known {
            k.retain(|&(_, t)| t + MEMORY > now);
        }
    }

    /// How much of a new jolt a person feels: each incident already known takes 30% off.
    pub(super) fn habit(&self, i: usize) -> Unit {
        let mut f = Unit::ONE;
        for _ in 0..self.known[i].len().min(10) {
            f = f.mul(pct(70));
        }
        f
    }
}
