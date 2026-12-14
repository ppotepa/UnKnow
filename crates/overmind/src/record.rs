//! The record: what a mind was given, in one line, and what it returned.

use crate::op::{act_word, item_word, spell_claim, Op};
use crate::society::Situation;
use kernel::{PersonId, Unit};
use world::{Evidence, Relation};

fn pct(u: Unit) -> u32 {
    u.0 as u32 * 100 / 65535
}

impl Situation {
    /// One line holding every field `Rules::decide` reads and nothing else, as
    /// `name:value` tokens in a fixed order; ids through `name`, as the operations do.
    pub fn spell(&self, name: &dyn Fn(PersonId) -> String) -> String {
        // Naming each field keeps this honest: a new field does not compile until it is
        // either spelled or set aside here.
        let Situation { me, sheet: _, temperament, tension, toward, met, view: _, mv, reading, weight: _, outcome, about, bears, mood, earshot, overheard, place, today, deal, stock, wants, purse, rank } = self;
        let claim = |c: &world::Claim| spell_claim(c, name);
        let rel = |r: &Relation| format!("{}/{}/{}", r.familiarity, r.liking, r.trust);
        let mut t = vec![format!("SIT {}", name(*me)), format!("warmth:{}", pct(temperament.warmth))];
        t.push(format!("tension:{}/{}/{}", pct(tension.anxiety), pct(tension.irritability), pct(tension.suspicion)));
        t.push(format!("standing({}):{}", name(mv.actor), rank));
        t.push(format!("toward({}):{}:{}", name(mv.actor), toward.liking, toward.trust));
        t.push(format!("met:{}", *met as u8));
        t.push(format!("move:{}", act_word(mv.act)));
        t.push(format!("from:{} to:{}", name(mv.actor), name(mv.target)));
        t.push(mv.topic.map_or("topic:-".to_string(), |c| format!("topic:{}", claim(&c))));
        t.push(format!("honest:{} outcome:{}", reading.honest as u8, format!("{outcome:?}").to_lowercase()));
        t.push(about.map_or("about:-".to_string(), |(p, r)| format!("about({}):{}", name(p), rel(&r))));
        for b in bears {
            let e = match b.evidence {
                Evidence::Hearsay => "hearsay",
                Evidence::Told => "told",
                Evidence::Witnessed => "witnessed",
                Evidence::Own => "own",
            };
            t.push(format!("bears:{}@{}", claim(&b.claim), e));
        }
        t.push(format!("mood:{} earshot:{} overheard:{}", pct(mood.level()), earshot.len(), *overheard as u8));
        t.push(format!("at:p{} d{}", place.0, today));
        t.push(deal.map_or("deal:-".to_string(), |d| format!("deal:{}>{} {} {} {}c", name(d.seller), name(d.buyer), item_word(d.item), d.count, d.coins)));
        t.push(format!("stock:{} wants:{} purse:{}", stock, *wants as u8, purse));
        t.join(" ")
    }
}

/// One block of text: the situation, then each operation chosen, one to a line.
/// What a mind is given and what it returns.
pub fn record(s: &Situation, ops: &[Op], name: &dyn Fn(PersonId) -> String) -> String {
    let mut out = s.spell(name);
    for op in ops {
        out.push_str("\n  ");
        out.push_str(&op.spell(name));
    }
    out.push('\n');
    out
}
