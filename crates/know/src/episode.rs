//! Episodic memory: what happened to one person, as events with a place, a
//! time, a weight and a feeling (FOUNDATION 7; decision 35).
//!
//! A recent ring holds the latest events; the salient ones are kept longer.
//! Old, unremarkable ones blur one role at a time instead of vanishing.
use crate::claim::Claim;
use kernel::{Hash64, PersonId, PlaceId};
use world::{Frame, Role};

const RECENT_CAP: usize = 64;
const KEPT_CAP: usize = 32;
/// An episode this salient moves to the kept store.
const KEEP_AT: u8 = 128;
/// An episode starts to blur after this many days, and not while this salient.
const FADE_FROM: u32 = 3;
/// Version 2 (4L1a) writes each claim's token as the message's text in hex; version 1 held the
/// frame's token, which `Claim::decode` still reads through the legacy reader.
const VERSION: u8 = 2;
const OLDEST: u8 = 1;
/// Order in which roles are blurred: details first.
const BLUR_ORDER: [Role; 5] = [Role::Place, Role::Thing, Role::Time, Role::Patient, Role::Agent];

/// One remembered event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Episode {
    pub id: u64,
    pub who: Vec<PersonId>,
    pub place: PlaceId,
    pub day: u32,
    pub minute: u16,
    pub frame: Claim,
    pub salience: u8,
    pub valence: i8,
    /// Ids of episodes that led to this one.
    pub causes: Vec<u64>,
    pub firsthand: bool,
}

/// What is being recalled by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cue {
    pub who: Option<PersonId>,
    pub place: Option<PlaceId>,
    pub frame: Option<Claim>,
    pub day: u32,
}

/// The memory of one person: a recent ring and a smaller kept store.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Episodes {
    recent: Vec<Episode>,
    kept: Vec<Episode>,
    last_fade: u32,
}

fn age_key(e: &Episode) -> (u32, u16) {
    (e.day, e.minute)
}

fn shared_roles(a: &Frame, b: &Frame) -> i32 {
    let mut n = 0;
    for r in Role::ALL {
        if a.is_absent(r) || b.is_absent(r) {
            continue;
        }
        let same = match r {
            Role::Agent => a.agent == b.agent,
            Role::Patient => a.patient == b.patient,
            Role::Thing => a.thing == b.thing,
            Role::Place => a.place == b.place,
            Role::Time => a.time == b.time,
        };
        n += i32::from(same);
    }
    n
}

impl Episodes {
    pub fn new() -> Episodes {
        Episodes::default()
    }

    /// Stores an event. Two events are never merged, however alike, unless
    /// they have one id, in which case the later record replaces the earlier.
    pub fn record(&mut self, e: Episode) {
        for list in [&mut self.recent, &mut self.kept] {
            if let Some(slot) = list.iter_mut().find(|x| x.id == e.id) {
                *slot = e;
                return;
            }
        }
        if self.recent.len() >= RECENT_CAP {
            self.recent.remove(0);
        }
        self.recent.push(e);
    }

    /// Moves salient recent episodes to the kept store and returns how many
    /// moved. When the store is full the lowest (salience, recency) goes,
    /// ties by the lower id.
    pub fn consolidate(&mut self, _today: u32) -> u32 {
        let mut moved = 0;
        let mut i = 0;
        while i < self.recent.len() {
            if self.recent[i].salience >= KEEP_AT {
                let e = self.recent.remove(i);
                self.kept.push(e);
                moved += 1;
            } else {
                i += 1;
            }
        }
        while self.kept.len() > KEPT_CAP {
            let worst = (0..self.kept.len())
                .min_by_key(|&k| {
                    let e = &self.kept[k];
                    (e.salience, age_key(e), e.id)
                })
                .unwrap_or(0);
            self.kept.remove(worst);
        }
        moved
    }

    /// The best `n` episodes for a cue: a match on person, place and frame,
    /// then recency and salience. Equal scores keep the lower id first.
    pub fn recall(&self, cue: &Cue, n: usize) -> Vec<&Episode> {
        let asked = cue.who.is_some() || cue.place.is_some() || cue.frame.is_some();
        let mut scored: Vec<(i32, &Episode)> = Vec::new();
        for e in self.recent.iter().chain(self.kept.iter()) {
            let mut m = 0;
            if cue.who.is_some_and(|w| e.who.contains(&w)) {
                m += 40;
            }
            if cue.place == Some(e.place) {
                m += 30;
            }
            if let Some(f) = &cue.frame {
                if e.frame.covers(f) {
                    m += 60;
                } else if f.covers(&e.frame) {
                    m += 40;
                }
                if e.frame.view().verb == f.view().verb {
                    m += 20;
                }
                m += 6 * shared_roles(e.frame.view(), f.view());
            }
            if asked && m == 0 {
                continue;
            }
            let days = cue.day.saturating_sub(e.day).min(32) as i32;
            scored.push((m + (32 - days) + i32::from(e.salience) / 8, e));
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
        scored.into_iter().take(n).map(|(_, e)| e).collect()
    }

    /// Old episodes of low salience blur one role, once per day that passes.
    /// An episode never gains a role, and none is dropped.
    pub fn fade(&mut self, today: u32) {
        if today <= self.last_fade {
            return;
        }
        self.last_fade = today;
        for e in self.recent.iter_mut().chain(self.kept.iter_mut()) {
            if e.salience >= KEEP_AT || today.saturating_sub(e.day) < FADE_FROM {
                continue;
            }
            for role in BLUR_ORDER {
                let f = e.frame.blur(role, &|_| 0, today);
                if f.specificity() < e.frame.specificity() {
                    e.frame = f;
                    break;
                }
            }
        }
    }

    /// How many are in the recent ring and in the kept store.
    pub fn len(&self) -> (usize, usize) {
        (self.recent.len(), self.kept.len())
    }

    pub fn is_empty(&self) -> bool {
        self.recent.is_empty() && self.kept.is_empty()
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.u32(self.last_fade).u32(self.recent.len() as u32);
        for e in self.recent.iter() {
            hash_episode(e, h);
        }
        h.u32(self.kept.len() as u32);
        for e in self.kept.iter() {
            hash_episode(e, h);
        }
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.push(VERSION);
        out.extend_from_slice(&self.last_fade.to_le_bytes());
        for list in [&self.recent, &self.kept] {
            out.extend_from_slice(&(list.len() as u16).to_le_bytes());
            for e in list.iter() {
                put_episode(e, out);
            }
        }
    }

    pub fn decode(b: &[u8]) -> Option<Episodes> {
        let mut r = Reader { b, i: 0 };
        if !(OLDEST..=VERSION).contains(&r.u8()?) {
            return None;
        }
        let last_fade = r.u32()?;
        let mut lists = [Vec::new(), Vec::new()];
        for (k, cap) in [RECENT_CAP, KEPT_CAP].into_iter().enumerate() {
            let n = r.u16()? as usize;
            if n > cap {
                return None;
            }
            for _ in 0..n {
                lists[k].push(get_episode(&mut r)?);
            }
        }
        if r.i != b.len() {
            return None;
        }
        let [recent, kept] = lists;
        Some(Episodes { recent, kept, last_fade })
    }
}

fn hash_episode(e: &Episode, h: &mut Hash64) {
    h.u64(e.id).u32(e.who.len() as u32);
    for p in &e.who {
        h.u32(p.0);
    }
    h.u32(e.place.0).u32(e.day).u16(e.minute);
    e.frame.hash_into(h);
    h.u8(e.salience).u8(e.valence as u8).u32(e.causes.len() as u32);
    for c in &e.causes {
        h.u64(*c);
    }
    h.u8(u8::from(e.firsthand));
}

fn put_episode(e: &Episode, out: &mut Vec<u8>) {
    out.extend_from_slice(&e.id.to_le_bytes());
    out.extend_from_slice(&(e.who.len() as u16).to_le_bytes());
    for p in &e.who {
        out.extend_from_slice(&p.0.to_le_bytes());
    }
    out.extend_from_slice(&e.place.0.to_le_bytes());
    out.extend_from_slice(&e.day.to_le_bytes());
    out.extend_from_slice(&e.minute.to_le_bytes());
    let token = e.frame.encode();
    out.extend_from_slice(&(token.len() as u16).to_le_bytes());
    out.extend_from_slice(token.as_bytes());
    out.push(e.salience);
    out.push(e.valence as u8);
    out.extend_from_slice(&(e.causes.len() as u16).to_le_bytes());
    for c in &e.causes {
        out.extend_from_slice(&c.to_le_bytes());
    }
    out.push(u8::from(e.firsthand));
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.i..self.i.checked_add(n)?)?;
        self.i += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
}

fn get_episode(r: &mut Reader) -> Option<Episode> {
    let id = r.u64()?;
    let nw = r.u16()? as usize;
    let mut who = Vec::new();
    for _ in 0..nw {
        who.push(PersonId(r.u32()?));
    }
    let place = PlaceId(r.u32()?);
    let day = r.u32()?;
    let minute = r.u16()?;
    let len = r.u16()? as usize;
    let frame = Claim::decode(std::str::from_utf8(r.take(len)?).ok()?)?;
    let salience = r.u8()?;
    let valence = r.u8()? as i8;
    let nc = r.u16()? as usize;
    let mut causes = Vec::new();
    for _ in 0..nc {
        causes.push(r.u64()?);
    }
    let firsthand = match r.u8()? {
        0 => false,
        1 => true,
        _ => return None,
    };
    Some(Episode { id, who, place, day, minute, frame, salience, valence, causes, firsthand })
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{Ref, Thing, Verb, When, Where};

    fn ep(id: u64, day: u32, who: u32, sal: u8, f: Frame) -> Episode {
        Episode { id, who: vec![PersonId(who)], place: PlaceId(1), day, minute: id as u16, frame: Claim::from_frame(&f), salience: sal, valence: 0, causes: vec![], firsthand: true }
    }

    fn deed(agent: u32, patient: u32) -> Frame {
        Frame::new(Verb::Attack)
            .agent(Ref::Person(PersonId(agent)))
            .patient(Ref::Person(PersonId(patient)))
            .at(Where::At(PlaceId(1)))
            .on(When::Day(5))
    }

    fn cue(who: Option<u32>, frame: Option<Claim>) -> Cue {
        Cue { who: who.map(PersonId), place: None, frame, day: 6 }
    }

    #[test]
    fn same_day_events_stay_apart_and_recall_ranks() {
        let mut m = Episodes::new();
        m.record(ep(1, 5, 10, 50, deed(10, 11)));
        m.record(ep(2, 5, 20, 50, Frame::new(Verb::Flee).agent(Ref::Person(PersonId(20))).at(Where::At(PlaceId(1))).on(When::Day(5))));
        assert_eq!(m.len(), (2, 0));
        assert_eq!(m.recall(&cue(Some(20), None), 2)[0].id, 2);
        assert_eq!(m.recall(&cue(Some(10), None), 5).len(), 1);
        let by_frame = m.recall(&cue(None, Some(Claim::from_frame(&deed(10, 11)))), 2);
        assert_eq!(by_frame[0].id, 1);
        m.record(ep(1, 5, 10, 60, deed(10, 11)));
        assert_eq!(m.len(), (2, 0));
    }

    #[test]
    fn consolidation_keeps_the_salient_deterministically() {
        let build = || {
            let mut m = Episodes::new();
            for i in 0..100u64 {
                m.record(ep(i, 1, 1, if i % 2 == 0 { 200 } else { 10 }, deed(1, 2)));
                if i % 10 == 9 {
                    m.consolidate(2);
                }
            }
            m.consolidate(2);
            m
        };
        let m = build();
        let (r, k) = m.len();
        assert!(r <= RECENT_CAP && k == KEPT_CAP);
        assert!(m.kept.iter().all(|e| e.salience == 200));
        // The lowest id of equal salience and recency-key order goes first.
        assert!(m.kept.iter().all(|e| e.id >= 36));
        let (mut a, mut b) = (Hash64::new(), Hash64::new());
        m.digest(&mut a);
        build().digest(&mut b);
        assert_eq!(a.finish(), b.finish());
    }

    #[test]
    fn fading_lowers_specificity_stepwise_and_invents_nothing() {
        let mut m = Episodes::new();
        let f = deed(1, 2).thing(Thing::None);
        m.record(ep(1, 1, 1, 10, f));
        let mut last = f.specificity();
        let mut changed = 0;
        for day in 2..40 {
            m.fade(day);
            m.fade(day);
            let now = m.recent[0].frame.view();
            assert!(now.specificity() <= last);
            assert!(last - now.specificity() <= 1 + 2);
            for r in Role::ALL {
                if f.is_absent(r) {
                    assert!(now.is_absent(r));
                }
            }
            if now.specificity() < last {
                changed += 1;
            }
            last = now.specificity();
        }
        assert!(changed >= 3 && m.len() == (1, 0));
        // A salient memory does not fade.
        let mut s = Episodes::new();
        s.record(ep(1, 1, 1, 250, f));
        s.fade(30);
        assert_eq!(*s.recent[0].frame.view(), f);
    }

    #[test]
    fn round_trip_and_digest() {
        let mut m = Episodes::new();
        for i in 0..5 {
            let mut e = ep(i, 3, 4, 140 + i as u8, deed(1, 2));
            e.causes = vec![i + 100];
            e.valence = -3;
            m.record(e);
        }
        m.consolidate(4);
        m.record(ep(9, 4, 4, 5, deed(2, 1)));
        let mut buf = Vec::new();
        m.encode(&mut buf);
        let back = Episodes::decode(&buf).unwrap();
        assert_eq!(back, m);
        let (mut a, mut b) = (Hash64::new(), Hash64::new());
        m.digest(&mut a);
        back.digest(&mut b);
        assert_eq!(a.finish(), b.finish());
        assert!(Episodes::decode(&buf[..buf.len() - 1]).is_none());
        assert!(Episodes::decode(&[]).is_none());
    }
}
