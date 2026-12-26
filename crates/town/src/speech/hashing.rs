//! The hash of the chat state (`hash_into`).
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

impl Chat {
    /// Who pledged to which project in talk.
    pub fn supports(&self) -> &[(u32, PersonId)] {
        &self.supports
    }

    /// Feeds everything the chat holds into a hash.
    pub fn hash_into(&self, h: &mut Hash64) {
        // Only the consumed keys affect future execution.
        for &(line, actor, addressee) in self.receipts.keys() {
            h.u8(0xd1).u64(line).u32(actor).u32(addressee);
        }
        h.u64(self.next_id).u32(self.next_conv).u64(self.convs.len() as u64);
        for c in &self.convs {
            h.u32(c.id).u64(c.last_at.0).u8(c.closed as u8);
            c.ctx.digest(h);
            for m in &c.members {
                h.u32(m.who.0).u8(m.engagement).u64(m.last.0);
            }
            for n in &c.newest {
                h.u32(n.0 .0).u64(n.1);
            }
            for r in &c.refs {
                h.u32(r.id).u16(r.concept as u16);
            }
            if let Some(q) = &c.quote {
                h.u8(1).u32(q.thing.0).u16(q.qty).u32(q.coins);
            }
            for q in &c.open {
                h.u8(2).u32(q.thing.0).u16(q.qty).u32(q.coins);
            }
            if self.organic.orders {
                if let Some(o) = &c.order {
                    h.u8(0x6F).u32(o.me.0).u32(o.asker.0).u16(o.good as u16).u16(o.unit.map_or(u16::MAX, |u| u as u16))
                        .u32(o.qty).u8(o.stage as u8).u8(o.quote.is_some() as u8);
                    if let Some(q) = o.quote { h.u32(q.thing.0).u16(q.qty).u32(q.coins); }
                }
            }
            for r in &c.relatives {
                h.u8(0x72).u32(r.pair.0.0).u32(r.pair.1.0).u64(r.line).u32(u32::from(r.node.0))
                    .u16(r.kind as u16).u8(r.many as u8).u64(r.at.0);
            }
            for &(by, to, topic) in &c.locations {
                h.u8(0x6C).u32(by.0).u32(to.0).u32(topic.place().0);
            }
            if self.organic.memory {
                h.u8(0x53).u64(c.started.0);
                if let Some(e) = &c.exchange {
                    h.u8(0x57).u32(e.by.0).u32(e.to.0).u8(e.latest as u8)
                        .u64(e.question).u8(e.in_focus as u8);
                    if let Some(answer) = &e.answer { h.bytes(&answer.to_bytes()); }
                    h.bytes(e.words.as_bytes());
                    if let Some((fp, line)) = &e.pair { h.u8(0x66).u64(*fp).bytes(line.as_bytes()); }
                }
                if let Some((by, fp)) = c.last_told { h.u8(0x74).u32(by.0).u64(fp); }
                if let Some((by, fp)) = c.last_heard { h.u8(0x75).u32(by.0).u64(fp); }
            }
            if let Some((pred, message)) = &c.follow_topic {
                h.u8(0x63).u16(*pred as u16).bytes(&message.to_bytes());
            }
            if let Some(asked) = &c.asked {
                h.u8(0x68).u64(asked.fingerprint());
            }
            if c.anchor != interpret::Anchor::None {
                h.u8(0x61).bytes(format!("{:?}", c.anchor).as_bytes());
            }
            if let Some(s) = &c.story {
                h.u8(0x6B).u64(s.day).u64(s.at.0).u8(s.aside as u8).u64(s.told.len() as u64);
                for source in s.told.iter().chain(&s.recent) { h.u64(*source); }
                if let Some(tale) = s.tale {
                    h.u8(0x74).u32(tale.narrator.0).u32(tale.audience.0).u32(tale.legend).u64(tale.heard).u8(tale.unknown_end as u8);
                }
                if let Some(topic) = &s.topic { h.bytes(&topic.to_bytes()); }
            }
            if let Some((by, to, asked)) = &c.which {
                h.u8(0x7B).u32(by.0).u32(to.0).bytes(&asked.to_bytes());
            }
            if let Some((by, to, source)) = c.dispute {
                h.u8(0x70).u32(by.0).u32(to.0).u64(source);
            }
            if let Some(s) = &c.suspended {
                h.u8(0x6A).bytes(format!("{:?}", s.anchor).as_bytes()).u64(s.at.0).u8(s.asides);
            }
            if let Some(q) = &c.claim {
                h.u8(0x65).u32(q.by.0).u32(q.to.0).u8(q.lied as u8).u8(q.interrupted as u8).u8(q.reminded as u8);
                if let Some(m) = &q.proposition { h.u8(0x67).u64(m.fingerprint()); }
                if let Some(fp) = q.question { h.u8(0x66).u64(fp); }
            }
            for id in &c.reports { h.u8(0x64).u64(*id); }
            for event in &c.delivered_news { h.u8(0x73); event.hash_into(h); }
            if let Some(q) = &c.clarification {
                h.u8(0x54).u32(q.player.0).u32(q.listener.0).bytes(q.original.as_bytes());
                match &q.trouble.kind {
                    Gap::Open { slot, .. } => { h.u8(*slot as u8); }
                    Gap::Unknown { span, class } => { h.u8(0xff).u64(span.0 as u64).u64(span.1 as u64).bytes(class.as_bytes()); }
                    Gap::Unexpected { .. } => {}
                }
            }
        }
        h.u64(self.pending.len() as u64);
        for p in &self.pending {
            h.u32(p.conv).u32(p.me.0).u32(p.speaker.0).u64(p.because).u64(p.due.0);
            // With the memory of events on, "now" in a question is the moment it was heard; else only the day counts.
            if self.organic.memory || p.heard_at.day() != p.due.day() {
                h.u8(0x48).u64(p.heard_at.0);
            }
            if p.looking {
                h.u8(0x4C);
            }
            if p.filled {
                h.u8(0x46);
            }
            if self.organic.memory {
                h.u8(p.understood as u8);
                match p.report {
                    Report::None => { h.u8(0); }
                    Report::Question => { h.u8(1); }
                    Report::Pair { question } => { h.u8(3).u64(question); }
                    Report::Answer { question, explicit_report } => { h.u8(2).u64(question).u8(explicit_report as u8); }
                }
            }
            if p.before.greet { h.u8(0x63); }
            if p.before.denies { h.u8(0x69); }
            if let Some(work) = p.work {
                use crate::answers::frames_q::Work;
                let (kind, node, goods) = match work {
                    Work::Who(n) => (1, n, None),
                    Work::Needs(n) => (2, n, None),
                    Work::TradeNeeds(n, goods) => (3, n, goods),
                    Work::Origin(n) => (4, n, None),
                };
                h.u8(0xd2).u8(kind).u32(u32::from(node)).u32(goods.map_or(u32::MAX, u32::from));
            }
            if p.before.information_only { h.u8(0x65); }
            if let Some(binding) = p.before.binding { h.u8(0x66).u8(binding as u8); }
            if let Some((thing, qty, coins)) = p.before.sale { h.u32(thing.0).u16(qty).u32(coins); }
            if let Some((a, d)) = p.before.question.as_deref() {
                h.u8(0x64).bytes(format!("{d:?}").as_bytes());
                if let Some(r) = a.readings.first() { h.u64(self.language.heard(r).0.fingerprint()); }
            }
            for (a, d) in &p.before.extra_questions {
                h.u8(0x67).bytes(format!("{d:?}").as_bytes());
                if let Some(r) = a.readings.first() { h.u64(self.language.heard(r).0.fingerprint()); }
            }
            if p.dialogue != reply::Dialogue::Ordinary || p.gap.is_some() {
                h.u8(0x62).bytes(format!("{:?}{:?}", p.dialogue, p.gap).as_bytes());
            }
            if let Some(line) = &p.completed {
                h.u8(0x55).bytes(line.as_bytes());
            }
        }
        for w in &self.watches {
            h.u32(w.me.0).u32(w.speaker.0).u64(w.decision).u64(w.at.0);
        }
        for (id, who, at) in &self.history {
            h.u64(*id).u32(who.0).u64(at.0);
        }
        h.u64(self.vocab.len() as u64);
        for (who, v) in &self.vocab {
            let (knows, says) = (v.knows.as_slice(), v.says.as_slice());
            h.u32(*who).u64(knows.len() as u64).u64(says.len() as u64);
            for c in knows {
                h.u16(*c as u16);
            }
            for c in says {
                h.u16(*c as u16);
            }
            for (c, n) in &v.heard {
                h.u16(*c as u16).u8(*n);
            }
        }
        for l in &self.loans {
            h.u32(l.thing.0).u32(l.lender.0).u32(l.borrower.0).u32(l.due_day);
            h.u16(l.item.0);
            if let Some(d) = l.decision {
                h.u64(d);
            }
        }
        for p in &self.promised {
            h.u32(p.id).u32(p.me.0).u32(p.speaker.0).u32(p.due_day).u64(p.mark as u64);
            h.u16(p.item.0).u8(u8::from(p.delivered));
            if let Some(d) = p.decision {
                h.u64(d);
            }
        }
        self.duties.hash_into(h);
        for (pr, who) in &self.supports {
            h.u32(*pr).u32(who.0);
        }
        let c = &self.counters;
        for n in [
            c.lines, c.replies, c.cancelled, c.sales, c.loans, c.loans_returned, c.loans_overdue, c.promises,
            c.promises_kept, c.promises_broken, c.supports, c.learnt,
        ] {
            h.u32(n);
        }
        if self.mode == SpeechMode::Organic {
            repertoire::hash_all(&self.repertoires, h);
            self.floor.hash_into(h);
            h.u8(0xC5).u64(self.open_greets.len() as u64);
            for g in &self.open_greets {
                h.u32(g.from.0).u32(g.to.map_or(u32::MAX, |p| p.0)).u64(g.at.0).u8(g.v.id);
            }
            for (who, v) in &self.last_item {
                h.u32(*who).u8(v.id);
            }
        }
        if self.organic.idiolect {
            h.u8(0x1D).u64(self.idioms.len() as u64);
            for (who, i) in &self.idioms {
                h.u32(*who).u8(i.opener).u8(i.yes).u8(i.no).u8(i.thanks).u8(i.farewell).u8(i.hedge);
            }
        }
        self.facts.hash_into(h);
        if self.organic.episodes {
            self.episodes.hash_into(h);
        }
        if self.organic.turns {
            self.turns.hash_into(h);
        }
        if self.organic.memory {
            h.u8(0x4D);
            self.memory.hash_into(h);
            self.impressions.hash_into(h);
        }
        if !self.last_claim.is_empty() {
            h.u8(0xC7).u64(self.last_claim.len() as u64);
            for ((a, b), c) in &self.last_claim {
                h.u32(*a).u32(*b).u32(u32::from(c.held.confidence.0)).bytes(&c.held.claim.message().to_bytes());
            }
        }
        self.tellings.hash_into(h);
        if !self.secrets.is_empty() {
            h.u8(0x5E).u64(self.secrets.len() as u64);
            for (who, claim) in self.secrets.keys() {
                h.u32(*who).bytes(claim);
            }
        }
    }
}
