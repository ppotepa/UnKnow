//! Groups and localities of one town with a mood and a standing of their own (packet 6S9).
//! A group is a fixed list of people, optionally tied to a place (a locality: the inn's
//! regulars, the farm's hands). Each day it is read from the people in it: its mood from
//! their tension, weighed by their standing as `Society::mood` does for the whole town;
//! its standing from how high its members stand in the town; its cohesion from the trust
//! its members hold in each other. What the group holds moves a quarter of the way to
//! the day's reading, so two groups of one town differ and keep differing across days,
//! and one bad day is felt for about a week. Whole numbers, 0 to 100, no hash map; read-only
//! to the society, so no hash of the town moves unless the owner turns it on in a run.

use crate::society::Society;
use kernel::{PersonId, Unit};
use world::Tension;

/// Share of the gap to today's reading that the group closes each day, in quarters.
pub const PULL: i32 = 1;
const OF: i32 = 4;

/// What a group holds, each 0 to 100.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Held {
    pub anxiety: u8,
    pub irritability: u8,
    pub suspicion: u8,
    /// How high its members stand in the town (mean).
    pub standing: u8,
    /// Mean trust its members hold in each other, 0 (full distrust) to 100.
    pub cohesion: u8,
}

impl Held {
    /// The mood as one level: the mean of the three tensions.
    pub fn mood(&self) -> u8 {
        ((self.anxiety as u16 + self.irritability as u16 + self.suspicion as u16) / 3) as u8
    }
}

/// One group: a name, an optional place (an index the caller owns), its members in id order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Group {
    pub name: String,
    pub place: Option<u32>,
    members: Vec<PersonId>,
    held: Option<Held>,
    /// Days read so far.
    pub days: u32,
}

impl Group {
    pub fn members(&self) -> &[PersonId] {
        &self.members
    }

    /// What the group holds; `None` before the first day.
    pub fn held(&self) -> Option<Held> {
        self.held
    }
}

/// All the groups of the town, in the order they were made.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Groups {
    groups: Vec<Group>,
}

fn pct(u: Unit) -> i64 {
    (u.0 as i64 * 100 + 32767) / 65535
}

/// `held` moves toward `today` by `PULL` of `OF` parts, at least one step, never past it.
fn pull(held: u8, today: u8) -> u8 {
    let d = today as i32 - held as i32;
    let step = if d == 0 { 0 } else { (d * PULL + d.signum() * (OF - 1)) / OF };
    (held as i32 + step).clamp(0, 100) as u8
}

impl Groups {
    pub fn new() -> Groups {
        Groups::default()
    }

    /// Makes a group; members are sorted and made unique. Returns its index.
    pub fn add(&mut self, name: &str, place: Option<u32>, mut members: Vec<PersonId>) -> usize {
        members.sort();
        members.dedup();
        self.groups.push(Group { name: name.to_string(), place, members, held: None, days: 0 });
        self.groups.len() - 1
    }

    pub fn all(&self) -> &[Group] {
        &self.groups
    }

    pub fn get(&self, i: usize) -> Option<&Group> {
        self.groups.get(i)
    }

    /// The groups a person belongs to, by index.
    pub fn of(&self, who: PersonId) -> Vec<usize> {
        (0..self.groups.len()).filter(|&i| self.groups[i].members.binary_search(&who).is_ok()).collect()
    }

    /// One day's reading of every group from the society and everybody's tension.
    pub fn day(&mut self, soc: &Society, tension: &[Tension]) {
        let rank: Vec<u8> = (0..soc.people.len() as u32).map(|i| soc.standing_of(PersonId(i))).collect();
        for g in &mut self.groups {
            let today = read(g, soc, tension, &rank);
            g.held = Some(match (g.held, today) {
                (_, None) => continue,
                (None, Some(t)) => t,
                (Some(h), Some(t)) => Held {
                    anxiety: pull(h.anxiety, t.anxiety),
                    irritability: pull(h.irritability, t.irritability),
                    suspicion: pull(h.suspicion, t.suspicion),
                    standing: pull(h.standing, t.standing),
                    cohesion: pull(h.cohesion, t.cohesion),
                },
            });
            g.days += 1;
        }
    }

    /// The groups ranked by standing, highest first; ties by index.
    pub fn ranked(&self) -> Vec<usize> {
        let key = |i: usize| self.groups[i].held.map_or(0, |h| h.standing);
        let mut v: Vec<usize> = (0..self.groups.len()).collect();
        v.sort_by(|&a, &b| key(b).cmp(&key(a)).then(a.cmp(&b)));
        v
    }

    /// A hash of the groups' holdings (not of the town).
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut put = |v: u64| {
            for b in v.to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for g in &self.groups {
            put(g.members.len() as u64);
            for m in &g.members {
                put(m.0 as u64);
            }
            put(g.days as u64);
            let x = g.held.unwrap_or_default();
            for v in [x.anxiety, x.irritability, x.suspicion, x.standing, x.cohesion] {
                put(v as u64);
            }
        }
        h
    }

    /// One line per group for a chronicle or a probe.
    pub fn lines(&self) -> Vec<String> {
        self.groups
            .iter()
            .map(|g| {
                let h = g.held.unwrap_or_default();
                format!("GROUP {} n={} mood={} standing={} cohesion={}", g.name, g.members.len(), h.mood(), h.standing, h.cohesion)
            })
            .collect()
    }
}

/// Today's reading of one group; `None` when it has no members in the town.
fn read(g: &Group, soc: &Society, tension: &[Tension], rank: &[u8]) -> Option<Held> {
    let ids: Vec<PersonId> = g.members.iter().copied().filter(|m| m.index() < rank.len()).collect();
    if ids.is_empty() {
        return None;
    }
    let (mut sum, mut w, mut st) = ([0i64; 3], 0i64, 0i64);
    for m in &ids {
        let k = 10 + rank[m.index()] as i64;
        let t = tension.get(m.index()).copied().unwrap_or_default();
        for (a, v) in sum.iter_mut().zip([t.anxiety, t.irritability, t.suspicion]) {
            *a += pct(v) * k;
        }
        w += k;
        st += rank[m.index()] as i64;
    }
    let (mut trust, mut pairs) = (0i64, 0i64);
    for &a in &ids {
        for &b in &ids {
            if a != b {
                trust += (soc.minds.relation(a, b).trust as i64 + 100) / 2;
                pairs += 1;
            }
        }
    }
    Some(Held {
        anxiety: (sum[0] / w) as u8,
        irritability: (sum[1] / w) as u8,
        suspicion: (sum[2] / w) as u8,
        standing: (st / ids.len() as i64) as u8,
        cohesion: if pairs == 0 { 50 } else { (trust / pairs) as u8 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::society::Persona;
    use world::{Sheet, Skill, Temperament};

    fn persona() -> Persona {
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: Unit::HALF, discipline: Unit::HALF, sociability: Unit::HALF, warmth: Unit::HALF, neuroticism: Unit::HALF } }
    }

    fn tense(p: u8) -> Tension {
        Tension { anxiety: Unit::from_percent(p), irritability: Unit::from_percent(p), suspicion: Unit::from_percent(p) }
    }

    /// Six people: 0..3 at the inn, trusting each other and trusted by all; 3..6 at the farm,
    /// distrustful and calm on the surface.
    fn town() -> (Society, Groups) {
        let mut soc = Society::new(vec![persona(); 6]);
        for a in 0..3u32 {
            for b in 0..3u32 {
                if a != b {
                    soc.minds.adjust(PersonId(a), PersonId(b), 50, 0, 60);
                }
            }
            for f in 3..6u32 {
                soc.minds.adjust(PersonId(f), PersonId(a), 50, 0, 70);
            }
        }
        for a in 3..6u32 {
            for b in 3..6u32 {
                if a != b {
                    soc.minds.adjust(PersonId(a), PersonId(b), 50, 0, -40);
                }
            }
        }
        let mut g = Groups::new();
        g.add("inn", Some(0), (0..3).map(PersonId).collect());
        g.add("farm", Some(1), (3..6).map(PersonId).collect());
        (soc, g)
    }

    fn tensions(inn: u8, farm: u8) -> Vec<Tension> {
        (0..6).map(|i| if i < 3 { tense(inn) } else { tense(farm) }).collect()
    }

    #[test]
    fn two_groups_of_one_town_differ_and_the_difference_persists() {
        let (soc, mut g) = town();
        for _ in 0..10 {
            g.day(&soc, &tensions(10, 70));
        }
        let (inn, farm) = (g.get(0).unwrap().held().unwrap(), g.get(1).unwrap().held().unwrap());
        assert!(farm.mood() > inn.mood() + 40, "{inn:?} {farm:?}");
        assert!(inn.standing > farm.standing, "{inn:?} {farm:?}");
        assert!(inn.cohesion > farm.cohesion + 30, "{inn:?} {farm:?}");
        assert_eq!(g.ranked(), vec![0, 1]);
        // Both groups feel the same from now on: the gap in mood closes slowly, not at once.
        g.day(&soc, &tensions(40, 40));
        let (i1, f1) = (g.get(0).unwrap().held().unwrap(), g.get(1).unwrap().held().unwrap());
        assert!(f1.mood() > i1.mood() + 20, "{i1:?} {f1:?}");
        for _ in 0..5 {
            g.day(&soc, &tensions(40, 40));
        }
        let (i6, f6) = (g.get(0).unwrap().held().unwrap(), g.get(1).unwrap().held().unwrap());
        assert!(f6.mood() > i6.mood(), "{i6:?} {f6:?}");
        assert!(f6.mood() < f1.mood());
        // The difference in standing and cohesion has no daily cause to fade: it stays.
        assert!(i6.standing > f6.standing && i6.cohesion > f6.cohesion);
        // After a month the moods meet.
        for _ in 0..30 {
            g.day(&soc, &tensions(40, 40));
        }
        let (i, f) = (g.get(0).unwrap().held().unwrap(), g.get(1).unwrap().held().unwrap());
        assert!(f.mood().abs_diff(i.mood()) <= 1, "{i:?} {f:?}");
    }

    #[test]
    fn the_same_days_give_the_same_groups_and_members_are_found() {
        let run = || {
            let (soc, mut g) = town();
            for d in 0..8u8 {
                g.day(&soc, &tensions(10 + d, 60));
            }
            g
        };
        assert_eq!(run().hash(), run().hash());
        let (soc, mut g) = town();
        assert_eq!(g.hash(), g.clone().hash());
        g.add("empty", None, vec![]);
        g.add("twins", None, vec![PersonId(1), PersonId(1), PersonId(0)]);
        g.day(&soc, &tensions(10, 10));
        assert_eq!(g.get(3).unwrap().members(), &[PersonId(0), PersonId(1)]);
        assert_eq!(g.of(PersonId(1)), vec![0, 3]);
        assert!(g.get(2).unwrap().held().is_none());
        assert_eq!(g.lines().len(), 4);
    }

    #[test]
    fn the_pull_reaches_its_target_and_never_passes_it() {
        for (h, t) in [(0u8, 100u8), (100, 0), (50, 51), (51, 50), (7, 7)] {
            let mut x = h;
            for _ in 0..60 {
                x = pull(x, t);
                assert!(x.abs_diff(t) <= h.abs_diff(t));
            }
            assert_eq!(x, t);
        }
    }
}
