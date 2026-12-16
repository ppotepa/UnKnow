//! Heads for speech as pointers over the context (packet 5S3).
//!
//! The five heads of `mind::heads` read the context's records and answer five questions, each as
//! a record id (the number of a record in the context) or a plain value:
//!
//! | question | head | points at | answer |
//! |----------|------|-----------|--------|
//! | whether | speech motive | the best act against silence | yes when the act scores above keeping quiet |
//! | which act | topic | a `Candidate` record | its id |
//! | to whom | recipient | a `Facing` or `Near` record | its id |
//! | which record to speak of | topic | a `Memory`, `Need`, `Thing`, `Open` or `Heard` record | its id |
//! | when | floor | the act, seen with its listener | seconds to hold, 0 for now (held only for a busy listener or a cooling motive) |
//!
//! Each record becomes the 18 features of the heads by a function of that record and, for a
//! person, of the `Relation` record that names the same person; no function reads the place of a
//! record. The best is the largest score, a tie going to the least canonical bytes
//! (`mind::pointer`), so the same records in another order give the same choices (ids differ, the
//! records they name are the same). Integers only.
//!
//! The pointers are counted and kept beside the decision (`Minds::last_pick`, `pick_tally`); no
//! rule takes them yet, and they are off unless `Minds::point_speech(true)`.

use kernel::{Fx, PersonId};
use lingua::mcl::{Context, Ent, Record};
use mind::heads::{self, at, Feats, Head};
use mind::pointer::{self, Item};

use super::Minds;
use crate::context::kind_of;

/// What the five heads chose over one context. Ids are places in the context's records.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pick {
    /// Whether to speak at all.
    pub whether: bool,
    /// The candidate record of the act, if any is there.
    pub act: Option<u8>,
    /// The `Facing` or `Near` record of the listener.
    pub to: Option<u8>,
    /// The record to speak of.
    pub about: Option<u8>,
    /// Seconds to hold the line back; 0 is now.
    pub when: u64,
}

/// What the pointers have counted (in no hash).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PickTally {
    pub picks: u32,
    pub speak: u32,
    pub with_listener: u32,
    pub with_subject: u32,
    pub held: u32,
    /// Picks whose act is not the candidate the rules took (same motive and message).
    pub act_differs: u32,
}

/// The last pick, with the person it was made for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PickNote {
    pub who: PersonId,
    pub pick: Pick,
}

fn pct(v: u8) -> Fx {
    Fx(i32::from(v.min(100)) * 65_536 / 100)
}

fn signed(v: i8) -> Fx {
    Fx(i32::from(v.clamp(-100, 100)) * 65_536 / 100)
}

fn kind_feature(motive: u8) -> usize {
    match motive {
        0 | 1 => at::KIND_NEED,
        2 | 3 => at::KIND_REPLY,
        _ => at::KIND_SOCIAL,
    }
}

/// The relation the context holds toward `who`: liking, familiarity, trust.
fn relation(ctx: &Context, who: &Ent) -> Option<(i8, i8, i8)> {
    ctx.records.iter().find_map(|r| match r {
        Record::Relation { to, liking, familiarity, trust, .. } if to == who => Some((*liking, *familiarity, *trust)),
        _ => None,
    })
}

fn person(ctx: &Context, who: &Ent, free: bool, near: Fx) -> Feats {
    let mut f = Feats::new().set(at::AVAILABLE, if free { Fx::ONE } else { Fx::ZERO }).set(at::NEARNESS, near).unknown(at::COMPETENCE);
    f = match relation(ctx, who) {
        Some((l, fam, t)) => f.set(at::LIKING, signed(l)).set(at::FAMILIAR, signed(fam.max(0))).set(at::TRUST, signed(t)),
        None => f.unknown(at::LIKING).unknown(at::FAMILIAR).unknown(at::TRUST),
    };
    f
}

/// The features of a record as a possible listener: `Facing` is free and near, `Near` as it stands.
fn listener(ctx: &Context, r: &Record) -> Option<Feats> {
    match r {
        Record::Facing { who, familiarity } => Some(person(ctx, who, true, Fx::ONE).set(at::FAMILIAR, pct(*familiarity))),
        Record::Near { who, busy, distance } => {
            let near = Fx::ONE - Fx(i32::from((*distance).min(5)) * 65_536 / 5);
            Some(person(ctx, who, !*busy, near))
        }
        _ => None,
    }
}

/// The features of a `Candidate` record as an act, with the moment's own: silence, the cooldown
/// and the hour.
fn act(ctx: &Context, r: &Record) -> Option<Feats> {
    let Record::Candidate { motive, urgency, relevance, cost, .. } = r else { return None };
    let mut f = Feats::new().set(kind_feature(*motive), Fx::ONE).set(at::URGENCY, pct(*urgency)).set(at::RELEVANCE, pct(*relevance)).set(at::COST, pct(*cost));
    for r in &ctx.records {
        if let Record::Now { minute, silence, cooldown, .. } = r {
            let awake = i64::from(*minute) - 6 * 60;
            let awake = if awake < 0 { awake + 24 * 60 } else { awake };
            f = f.set(at::FATIGUE, Fx((awake.min(16 * 60) * 65_536 / (16 * 60)) as i32));
            f = f.set(at::SINCE_LAST, Fx((i64::from(*silence).min(60) * 65_536 / 60) as i32));
            f = f.set(at::COOLDOWN, Fx((i64::from(*cooldown).min(10) * 65_536 / 10) as i32));
        }
    }
    Some(f)
}

/// The features of a record as something to speak of.
fn subject(r: &Record) -> Option<Feats> {
    Some(match r {
        Record::Memory { sureness, .. } => Feats::new().set(at::KIND_REPLY, Fx::ONE).set(at::RELEVANCE, pct(*sureness)),
        Record::Need { pressure, .. } => Feats::new().set(at::KIND_NEED, Fx::ONE).set(at::URGENCY, pct(*pressure)).set(at::RELEVANCE, pct(*pressure)),
        Record::Thing { .. } => Feats::new().set(at::KIND_NEED, Fx::ONE).set(at::RELEVANCE, Fx::from_ratio(1, 2)),
        Record::Open { .. } => Feats::new().set(at::KIND_REPLY, Fx::ONE).set(at::URGENCY, Fx::from_ratio(1, 2)).set(at::RELEVANCE, Fx::from_ratio(3, 4)),
        Record::Heard { clarity, addressed, .. } => {
            let f = Feats::new().set(at::KIND_REPLY, Fx::ONE).set(at::RELEVANCE, pct(*clarity));
            if *addressed {
                f.set(at::URGENCY, Fx::from_ratio(3, 4))
            } else {
                f
            }
        }
        _ => return None,
    })
}

/// The ids and keys of the records `f` makes features of.
fn items<'a>(ctx: &'a Context, keys: &'a [Vec<u8>], f: impl Fn(&Record) -> Option<Feats>) -> (Vec<u8>, Vec<Item<'a>>) {
    let mut ids = Vec::new();
    let mut out = Vec::new();
    for (i, r) in ctx.records.iter().enumerate() {
        if let Some(feats) = f(r) {
            ids.push(i as u8);
            out.push(Item { feats, key: &keys[i] });
        }
    }
    (ids, out)
}

impl Minds {
    /// Makes the heads point over the context of each organic decision, counted and kept; off by
    /// default and without effect on what is said.
    pub fn point_speech(&mut self, on: bool) {
        self.pointing = on;
    }

    pub fn points_speech(&self) -> bool {
        self.pointing && self.cfg.mode != super::Mode::Rules
    }

    pub fn pick_tally(&self) -> PickTally {
        self.pick_tally
    }

    pub fn last_pick(&self) -> Option<PickNote> {
        self.last_pick
    }

    /// What `who`'s heads choose over `ctx`, from the mind's present state (it does not step);
    /// a mind that does not exist chooses nothing.
    pub fn pick_speech(&self, who: PersonId, ctx: &Context) -> Pick {
        let Some(st) = self.states.get(who.index()) else { return Pick::default() };
        let (t, mask) = (&self.topo, &self.cfg.mask);
        let keys: Vec<Vec<u8>> = ctx.records.iter().map(Record::to_bytes).collect();
        let (act_ids, acts) = items(ctx, &keys, |r| act(ctx, r));
        let (to_ids, tos) = items(ctx, &keys, |r| listener(ctx, r));
        let (about_ids, abouts) = items(ctx, &keys, subject);
        let a = pointer::point(t, st, mask, Head::Topic, &acts);
        let to = pointer::point(t, st, mask, Head::Recipient, &tos);
        let about = pointer::point(t, st, mask, Head::Topic, &abouts);
        let mut pick = Pick { act: a.map(|i| act_ids[i]), to: to.map(|i| to_ids[i]), about: about.map(|i| about_ids[i]), ..Pick::default() };
        if let Some(i) = a {
            // The act as it would be said to its listener: the moment, the listener and the act.
            let mut f = acts[i].feats;
            if let Some(j) = to {
                let l = &tos[j].feats;
                for k in [at::LIKING, at::FAMILIAR, at::TRUST, at::AVAILABLE, at::NEARNESS] {
                    f = if l.is_unknown(k) { f.unknown(k) } else { f.set(k, l.get(k)) };
                }
            }
            // Whether: the act is worth more to the head than keeping quiet, which is scored as
            // a silent candidate in the same moment.
            let quiet = Feats::new().set(at::KIND_SILENT, Fx::ONE);
            pick.whether = heads::score(t, st, mask, Head::SpeechMotive, &f) > heads::score(t, st, mask, Head::SpeechMotive, &quiet);
            // When: as in play, the floor holds a line back only for a reason the features show,
            // the listener busy or the motive cooling; a hold is at least a minute.
            let fl = heads::score(t, st, mask, Head::Floor, &f);
            let busy = !f.is_unknown(at::AVAILABLE) && f.get(at::AVAILABLE) < Fx::from_ratio(1, 2);
            if pick.whether && fl < Fx::ZERO && (busy || f.get(at::COOLDOWN) > Fx::ZERO) {
                pick.when = 60 * (1 + (((-fl.0) as u64 * 3) >> 16));
            }
        }
        pick
    }

    /// Picks over `ctx`, counts it and keeps it; `rules` is the motive, urgency, relevance and
    /// cost of the candidate the rules took.
    pub fn note_pick(&mut self, who: PersonId, ctx: &Context, rules: Option<[u8; 4]>) -> Pick {
        let pick = self.pick_speech(who, ctx);
        let t = &mut self.pick_tally;
        t.picks += 1;
        t.speak += u32::from(pick.whether);
        t.with_listener += u32::from(pick.to.is_some());
        t.with_subject += u32::from(pick.about.is_some());
        t.held += u32::from(pick.when > 0);
        let took = pick.act.and_then(|i| match ctx.records.get(i as usize) {
            Some(Record::Candidate { motive, urgency, relevance, cost, .. }) => Some([*motive, *urgency, *relevance, *cost]),
            _ => None,
        });
        t.act_differs += u32::from(rules.is_some() && took != rules);
        self.last_pick = Some(PickNote { who, pick });
        pick
    }
}

/// The id of the record in `ctx` that is byte for byte `r`.
pub fn id_of(ctx: &Context, r: &Record) -> Option<u8> {
    let b = r.to_bytes();
    ctx.records.iter().position(|x| x.to_bytes() == b).map(|i| i as u8)
}

/// The kind name of a pick's record, for traces.
pub fn kind_name(ctx: &Context, id: u8) -> &'static str {
    ctx.records.get(id as usize).map_or("none", |r| crate::context::NAMES[kind_of(r)])
}
