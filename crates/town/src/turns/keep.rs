//! What the turns keep, hashed in order.

use super::*;

impl Turns {
    /// Feeds what is kept into a hash, in order.
    pub fn hash_into(&self, h: &mut Hash64) {
        if self.is_empty() {
            return;
        }
        h.u8(0x4F).u64(self.items.len() as u64);
        for i in &self.items {
            h.u32(i.me.0).u32(i.to.0).bytes(format!("{:?}", i.kind).as_bytes()).u64(i.due.0).u64(i.because).bytes(i.text.as_bytes());
            if let Some(Expectation::AnswerUntil(end) | Expectation::ReturnUntil(end)) = i.expectation {
                // Kind distinguishes return from answer. Topic can settle either
                // even though a question carries no stock count.
                h.u8(0x45).u64(end.0);
                if let Some(topic) = i.topic {
                    h.u8(1).u32(topic as u32);
                } else {
                    h.u8(0);
                }
                // Only a set that is more than the one topic above changes the digest.
                if i.open.len() > 1 || i.open.iter().any(|r| r.slot != Slot::Answer) {
                    h.u8(0x52).u64(i.open.len() as u64);
                    for r in &i.open {
                        h.u8(r.slot as u8);
                        if let Some(topic) = r.topic {
                            h.u8(1).u32(topic as u32);
                        } else {
                            h.u8(0);
                        }
                    }
                }
            }
            if let Some(qty) = i.qty {
                h.u8(0x51).u32(qty);
                if let Some(topic) = i.topic {
                    h.u32(topic as u32);
                }
            }
        }
        for r in &self.runs {
            h.u32(r.me.0).u32(r.to.0).u32(r.conv).u32(r.n).u64(r.last.0);
        }
        for w in &self.walked {
            h.u32(w.me.0).u32(w.to.0).u64(w.until.0).u8(w.parting as u8);
            if w.declined {
                h.u8(0x44);
            }
        }
        for p in &self.pressed {
            h.u8(0x50).u32(p.me.0).u32(p.to.0).u8(p.why as u8).u8(p.left);
        }
        for w in &self.wronged {
            h.u8(0x57).u32(w.0 .0).u32(w.1 .0).u64(w.2);
        }
        for w in &self.woken {
            h.u32(w.0 .0).u64(w.1 .0);
        }
        for s in &self.shared_stock {
            h.u8(0x53).u32(s.me.0).u32(s.to.0).u32(s.concept as u32).u32(s.qty).u64(s.day);
        }
        for n in &self.needs {
            h.u8(0x4E).u32(n.0 .0).u32(n.1 .0).u64(n.2);
        }
        for b in &self.bound {
            h.u8(0x42).u32(b.me.0).u32(b.to.0).u32(b.qty);
            h.u32(b.topic.map_or(u32::MAX, |c| c as u32)).u32(b.unit.map_or(u32::MAX, |c| c as u32));
        }
    }
}
