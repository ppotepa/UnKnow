//! Moods and strains: how a person's tension rests, drifts and is eased.

use super::*;

pub(super) fn lerp_t(a: Tension, b: Tension, t: Unit) -> Tension {
    Tension {
        anxiety: a.anxiety.lerp(b.anxiety, t),
        irritability: a.irritability.lerp(b.irritability, t),
        suspicion: a.suspicion.lerp(b.suspicion, t),
    }
}

pub(super) fn part_of(t: &mut Tension, part: u32) -> &mut Unit {
    match part {
        0 => &mut t.anxiety,
        1 => &mut t.irritability,
        _ => &mut t.suspicion,
    }
}

pub(super) fn add_capped(a: Tension, b: Tension) -> Tension {
    let f = |x: Unit, y: Unit| Unit(x.0.saturating_add(y.0).min(MOOD_CAP));
    Tension { anxiety: f(a.anxiety, b.anxiety), irritability: f(a.irritability, b.irritability), suspicion: f(a.suspicion, b.suspicion) }
}

pub(super) fn pct(p: u8) -> Unit {
    Unit::from_percent(p)
}

pub(super) fn mean2(a: Unit, b: Unit) -> Unit {
    Unit(((a.0 as u32 + b.0 as u32) / 2) as u16)
}

impl Sim {
    /// The mean of the current tensions of a group's members.
    pub(super) fn group_mean(&self, g: usize) -> Tension {
        let members = &self.groups[g].members;
        let n = members.len() as u64;
        let mean = |f: fn(&Tension) -> Unit| Unit((members.iter().map(|m| f(&self.tension[m.index()]).0 as u64).sum::<u64>() / n) as u16);
        Tension { anxiety: mean(|t| t.anxiety), irritability: mean(|t| t.irritability), suspicion: mean(|t| t.suspicion) }
    }

    /// The locality's mood: the mind of the place.
    pub fn mood(&self) -> Tension {
        self.mood
    }

    /// Switches spontaneous incidents on or off. Shocks made by calling `shock` still happen.
    pub fn set_incidents(&mut self, on: bool) {
        self.incidents_on = on;
    }

    /// The lasting strain: troubles that do not pass in days.
    pub fn strain(&self) -> Tension {
        self.strain
    }

    /// Switches strain events on or off.
    pub fn set_strain_events(&mut self, on: bool) {
        self.strain_on = on;
    }

    /// Sets the strain; the mood and the people move to their resting levels for it.
    pub fn set_strain(&mut self, strain: Tension) {
        self.strain = strain;
        self.set_mood(self.rest_target());
    }

    /// Where the mood rests: the people's mean rest plus the strain.
    pub(super) fn rest_target(&self) -> Tension {
        lerp_t(add_capped(self.mean_rest, self.strain), self.world_mood, pct(15))
    }

    /// Sets the locality's mood and moves everybody to their resting level for it.
    pub fn set_mood(&mut self, mood: Tension) {
        self.mood = mood;
        for i in 0..self.tension.len() {
            self.tension[i] = self.resting(i);
            self.stamp[i] = self.now.0;
        }
    }

    pub(super) fn half_life(&self, i: usize) -> u64 {
        let n = self.world.people[i].temperament.neuroticism.0 as u64;
        2 * GameTime::HOUR + n * 6 * GameTime::HOUR / 65535
    }

    pub(super) fn resting(&self, i: usize) -> Tension {
        let base = lerp_t(self.world.people[i].rest, self.mood, pct(50));
        let gs = &self.member_of[i];
        if gs.is_empty() {
            return base;
        }
        let k = gs.len() as u32;
        let mean = |f: fn(&Tension) -> Unit| Unit((gs.iter().map(|&g| f(&self.group_moods[g]).0 as u32).sum::<u32>() / k) as u16);
        let gm = Tension { anxiety: mean(|t| t.anxiety), irritability: mean(|t| t.irritability), suspicion: mean(|t| t.suspicion) };
        lerp_t(base, gm, pct(25))
    }

    pub(super) fn evaluate(&self, i: usize, at: u64) -> Tension {
        let rest = self.resting(i);
        let t = self.tension[i];
        let (el, hl) = (at.saturating_sub(self.stamp[i]), self.half_life(i));
        Tension {
            anxiety: decay_toward(t.anxiety, rest.anxiety, el, hl),
            irritability: decay_toward(t.irritability, rest.irritability, el, hl),
            suspicion: decay_toward(t.suspicion, rest.suspicion, el, hl),
        }
    }

    pub(super) fn settle_all(&mut self) {
        let now = self.now.0;
        for i in 0..self.tension.len() {
            self.tension[i] = self.evaluate(i, now);
            self.stamp[i] = now;
            self.hurry[i] = self.tension[i].anxiety > pct(38);
        }
    }

    pub(super) fn mood_pass(&mut self) {
        self.settle_all();
        let n = self.tension.len() as u64;
        if n == 0 {
            return;
        }
        let mean = |f: fn(&Tension) -> Unit| Unit((self.tension.iter().map(|t| f(t).0 as u64).sum::<u64>() / n) as u16);
        let target = Tension {
            anxiety: mean(|t| t.anxiety),
            irritability: mean(|t| t.irritability),
            suspicion: mean(|t| t.suspicion),
        };
        let m = self.mood;
        let rest = self.rest_target();
        let back = |v: Unit, r: Unit| decay_toward(v, r, MOOD_EVERY, 3 * GameTime::DAY);
        let moved = Tension {
            anxiety: back(m.anxiety, rest.anxiety),
            irritability: back(m.irritability, rest.irritability),
            suspicion: back(m.suspicion, rest.suspicion),
        };
        self.mood = lerp_t(moved, target, Unit((PULL * 65535 / 1000) as u16));
        for g in 0..self.groups.len() {
            let mean = self.group_mean(g);
            self.group_moods[g] = lerp_t(self.group_moods[g], mean, pct(10));
        }
    }
}

impl Sim {
    /// Lowers a person's tension parts by `amount`, never below their own rest.
    pub(super) fn relieve(&mut self, k: usize, amount: Unit) {
        let floor = self.world.people[k].rest;
        let t = self.tension[k];
        self.tension[k] = Tension {
            anxiety: t.anxiety.saturating_sub(amount).max(floor.anxiety.min(t.anxiety)),
            irritability: t.irritability.saturating_sub(amount).max(floor.irritability.min(t.irritability)),
            suspicion: t.suspicion.saturating_sub(amount).max(floor.suspicion.min(t.suspicion)),
        };
    }

    pub(super) fn jolt(&mut self, i: usize, kind: ShockKind, gain: Unit) {
        let side = gain.mul(pct(15));
        let t = &mut self.tension[i];
        let main = match kind {
            ShockKind::Fright => {
                t.irritability = t.irritability.saturating_add(side);
                t.suspicion = t.suspicion.saturating_add(side);
                &mut t.anxiety
            }
            ShockKind::Insult => {
                t.anxiety = t.anxiety.saturating_add(side);
                t.suspicion = t.suspicion.saturating_add(side);
                &mut t.irritability
            }
            ShockKind::Theft => {
                t.anxiety = t.anxiety.saturating_add(side);
                t.irritability = t.irritability.saturating_add(side);
                &mut t.suspicion
            }
        };
        *main = main.saturating_add(gain);
    }

    /// The people out of doors on a place or on the tiles around it.
    fn around(&self, place: &world::Place) -> Vec<usize> {
        let on = |b: &Body| {
            let t = tile_of(b.x, b.y);
            b.floor == Floor::Out
                && t.x >= place.corner.x - 1
                && t.x <= place.corner.x + place.width
                && t.y >= place.corner.y - 1
                && t.y <= place.corner.y + place.height
        };
        (0..self.bodies.len()).filter(|&k| on(&self.bodies[k])).collect()
    }

    /// The largest company in a building: somebody and all whom they see; of two as large the one of the smaller id.
    fn gathering(&self, place: PlaceId) -> Vec<usize> {
        let inside: Vec<usize> = (0..self.bodies.len()).filter(|&k| self.bodies[k].inside() == Some(place)).collect();
        let seen_by = |k: usize| inside.iter().copied().filter(|&j| j == k || self.meet(k, j, i32::MAX)).collect::<Vec<_>>();
        inside.iter().map(|&k| seen_by(k)).reduce(|best, next| if next.len() > best.len() { next } else { best }).unwrap_or_default()
    }

    /// Evening relief: three or more people together in the tavern or the square each lose a little tension.
    pub(super) fn relief(&mut self) {
        self.settle_all();
        let mut eased = false;
        for pi in 0..self.world.places.len() {
            let place = self.world.places[pi].clone();
            if !matches!(place.kind, world::PlaceKind::Tavern | world::PlaceKind::Square) {
                continue;
            }
            let here = if place.indoor { self.gathering(place.id) } else { self.around(&place) };
            if here.len() >= 3 {
                let mut mood_eased = false;
                if self.last_incident_day != Some(self.now.day()) && !eased {
                    eased = true;
                    mood_eased = true;
                    let m = self.mood;
                    let rest = self.rest_target();
                    let down = |v: Unit, r: Unit| v.saturating_sub(pct(MOOD_RELIEF)).max(r.min(v));
                    self.mood = Tension {
                        anxiety: down(m.anxiety, rest.anxiety),
                        irritability: down(m.irritability, rest.irritability),
                        suspicion: down(m.suspicion, rest.suspicion),
                    };
                }
                self.emit(Happening::Relief { place: place.id, count: here.len().min(255) as u8, mood: mood_eased });
                for k in here {
                    self.relieve(k, pct(4));
                    self.emit(Happening::Eased { who: PersonId(k as u32), place: place.id });
                }
            }
        }
    }
}
