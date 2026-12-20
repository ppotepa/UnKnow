//! The digest of a town's own state (`Life::hash`). Split out of `lib.rs` (card A03); the layout of the bytes is unchanged.

use super::*;
use kernel::Hash64;

impl Life {
    /// A hash of the town's own state: vectors, intents, posted entries.
    pub fn hash(&self) -> u64 {
        self.hash_with_vocab(false, true)
    }

    /// `before_steal` and `pending` select the layouts of older checkpoints: the Steal vocabulary entry, and the lines
    /// of the scheduler (S07), are each absent from them.
    pub(crate) fn hash_with_vocab(&self, before_steal: bool, pending: bool) -> u64 {
        let mut h = Hash64::new();
        h.u32(1).u64(self.seed).u64(self.folk as u64).u64(self.vectors.len() as u64);
        if self.conversations.enabled {
            self.conversations.hash_into(&mut h);
        }
        let policy = self.will.version().unwrap_or("unversioned");
        h.u64(policy.len() as u64).bytes(policy.as_bytes());
        for v in &self.vectors {
            v.hash_into(&mut h);
        }
        h.u64(self.plans.len() as u64);
        for list in &self.plans {
            h.u32(list.len() as u32);
            for p in list {
                h.u8(p.intent.kind() as u8).u32(p.mark).u64(p.until.0).u32(p.told.len() as u32);
                intent_hash(&p.intent, &mut h);
                for recipient in &p.told { h.u32(recipient.0); }
                match p.sought {
                    None => { h.u8(0); }
                    Some(Goal::Person(who)) => { h.u8(1).u32(who.0); }
                    Some(Goal::Place(place)) => { h.u8(2).u32(place.0); }
                }
            }
        }
        h.u64(self.posted.len() as u64);
        for p in &self.posted {
            p.claim.hash_into(&mut h);
            h.u32(p.author.0).u32(p.until).u32(p.mark);
        }
        h.u64(self.requests.len() as u64);
        for r in &self.requests {
            r.want.hash_into(&mut h);
            h.u32(r.id).u32(r.author.0).u32(r.mark).u32(r.done.unwrap_or(u32::MAX)).u8(r.lapsed as u8).u8(r.false_claim as u8);
            h.u32(r.day).u8(r.done.is_some() as u8).u8(r.gone.is_some() as u8).u32(r.gone.unwrap_or(0));
            match &r.by {
                None => { h.u8(0); }
                Some((who, claim)) => { h.u8(1).u32(who.0); claim.hash_into(&mut h); }
            }
            h.u64(r.backers.len() as u64);
            for b in &r.backers {
                h.u32(b.0 .0).u16(b.1);
            }
            h.u64(r.terms.len() as u64);
            for t in &r.terms {
                h.u32(t.taker.0).u32(t.with.0).u16(t.reward).u32(t.mark).u8(t.answer as u8);
                h.u32(t.day);
            }
        }
        h.u64(self.hunts.len() as u64);
        for k in &self.hunts {
            h.u32(k.who.0).u32(k.request).u64(k.next.0).u64(k.until.0);
            h.u32(k.with.0).u32(k.mark).u8(k.out as u8);
        }
        self.tales.hash_into(&mut h);
        self.hash_reasons(&mut h);
        h.u64(self.avoids.len() as u64);
        for &(who, place, until, mark) in &self.avoids { h.u32(who.0).u32(place.0).u32(until).u32(mark); }
        for day in [&self.days.today, &self.days.yesterday] {
            h.u64(day.day).u64(day.incidents.len() as u64);
            for &(kind, place) in &day.incidents { h.u8(kind).u32(place.0); }
            h.u64(day.quarrels.len() as u64);
            for &(a, b) in &day.quarrels { h.u32(a.0).u32(b.0); }
        }
        h.u64(self.days.prices.len() as u64);
        for &(item, price) in &self.days.prices { h.u8(item as u8).u32(price); }
        self.marks.hash_into(&mut h);
        h.u64(self.next_tick.0);
        if let Some(m) = &self.minds {
            m.hash_into(&mut h);
        }
        if self.affect {
            h.u8(0xAF).u64(self.feel_next.0);
        }
        if let Some(l) = &self.living {
            h.u8(0x11);
            l.digest(&mut h);
            self.projects.digest(&mut h);
            if let Some(n) = &self.needs {
                n.hash_into(&mut h);
            }
        }
        if let Some(c) = &self.culture {
            c.hash_into(&mut h);
        }
        if let Some(a) = &self.attention {
            a.hash_into(&mut h);
        }
        self.hash_wait(&mut h);
        if self.speech_mode == organic::SpeechMode::Organic {
            h.u8(0x0A);
            self.chat.tastes().hash_into(&mut h);
            self.chat.motives().hash_suspicion(&mut h, pending);
            self.chat.variants().hash_into(&mut h);
        }
        if self.chat.used() {
            h.u8(0xC4);
            self.chat.hash_with_vocab(&mut h, before_steal);
        }
        if !self.opps.is_empty() {
            h.u8(0x0B);
            self.opps.hash_into(&mut h);
        }
        if !self.trades.is_empty() {
            h.u8(0x7D);
            self.trades.hash_into(&mut h);
        }
        h.finish()
    }
}

/// Feeds the fields of an intent into a hash.
fn intent_hash(i: &Intent, h: &mut Hash64) {
    match i {
        Intent::Tell { to, claim } | Intent::Ask { of: to, claim } => {
            h.u32(to.0);
            claim.hash_into(h);
        }
        Intent::Warn { claim } | Intent::Post { claim } => claim.hash_into(h),
        Intent::Avoid { place, until } => {
            h.u32(place.0).u32(*until);
        }
        Intent::Request { want, reward } => {
            want.hash_into(h);
            h.u16(*reward);
        }
        Intent::Offer { to, thing } => {
            h.u32(to.0);
            claims::gives(*thing).hash_into(h);
        }
        Intent::Nothing => {}
    }
}
