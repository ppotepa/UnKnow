//! Setters, getters and takers of `Chat` state, and the outbox.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

impl Chat {
    /// Tells the chat whose names the player knows; a resident names nobody else.
    pub fn set_known_names(&mut self, mut who: Vec<u32>) {
        who.sort_unstable();
        who.dedup();
        if self.known_names.as_ref() != Some(&who) {
            self.known_names = Some(who);
        }
    }

    /// Whether a resident may say `who`'s name: the player knows it (or nothing is tracked).
    pub fn nameable(&self, who: PersonId) -> bool {
        self.known_names.as_ref().is_none_or(|k| k.binary_search(&who.0).is_ok())
    }

    /// Starts (or stops) cultural variants; call with `Variants::new` at the organic start.
    pub fn set_variants(&mut self, v: Variants) {
        self.variants = v;
    }

    pub fn variants(&self) -> &Variants {
        &self.variants
    }

    /// The variation `who` uses for `plan` as the next line, and what it carries. The default
    /// (and no variants) when they are off.
    pub(crate) fn vary(&self, who: PersonId, plan: &SpeechPlan) -> (lingua::voice::Variation, LineVar) {
        let mut lv = LineVar::default();
        let mut profile = self.vocab.get(&who.0).map_or_else(Profile::default, |v| v.profile);
        if self.organic.synonyms {
            if profile.seed == 0 && self.variants.is_on() {
                profile.seed = synonym_profile_seed(self.variants.seed(), who);
            }
        } else {
            if profile.accuracy >= 1000 {
                profile.seed = 0;
            }
            profile.vocabulary = 0;
        }
        // The stable profile with the mood (`vocab_of`), then toward this listener: the register of the plan is the relation.
        let idiom = if self.organic.idiolect { crate::idiolect::toward(self.idioms.get(&who.0).copied().unwrap_or_default(), plan.register) } else { Default::default() };
        if !self.variants.is_on() {
            return (lingua::voice::Variation { idiom, profile, ..Default::default() }, lv);
        }
        let id = self.next_id;
        let rng = |k: u64| draw(self.variants.seed(), stream::TALK, id, 0x4B32 + k, who.0 as u64);
        if plan.utt.act == Act::Greet && plan.register != lingua::marks::Register::Curt {
            lv.greeting = Some(self.variants.choose(who, Domain::Greeting, rng(0)));
        }
        if let Some(c) = &plan.utt.content {
            let mut cs = Vec::new();
            concepts_of(c, &mut cs);
            if cs.iter().any(|c| lingua::voice::Variation::item_varies(*c)) {
                lv.item = Some(self.variants.choose(who, Domain::ItemWord, rng(1)));
            }
        }
        let var = lingua::voice::Variation { greeting: lv.greeting.map_or(0, |v| v.id), item: lv.item.map_or(0, |v| v.id), idiom, profile };
        (var, lv)
    }

    /// The variants of the line about to be said; its routing takes them.
    pub(crate) fn set_next_line_var(&mut self, lv: LineVar) {
        self.next_line_var = Some(lv);
    }

    pub fn used(&self) -> bool {
        self.used
    }

    pub fn via_counts(&self) -> ViaCounts {
        self.via
    }

    /// Counts one line of the speech act it carries (packet 7S6). In no hash.
    pub(crate) fn count_act(&mut self, act: &Act) {
        if let Some(slot) = Act::ALL.iter().position(|a| a == act) {
            self.counters.acts[slot] += 1;
        }
    }

    /// How many deed receipts the chat holds (one per addressed line that carried a deed, never pruned).
    pub fn receipt_count(&self) -> usize {
        self.receipts.len()
    }

    pub fn counters(&self) -> Counters {
        self.counters
    }

    /// Who `who` is talking with now, the most engaged of them.
    pub fn engaged(&self, who: PersonId) -> Option<PersonId> {
        self.convs
            .iter()
            .filter(|c| !c.closed)
            .filter(|c| c.members.iter().any(|m| m.who == who && m.engagement > 0))
            .flat_map(|c| c.members.iter().filter(|m| m.who != who && m.engagement > 0))
            .max_by_key(|m| (m.engagement, std::cmp::Reverse(m.who.0)))
            .map(|m| m.who)
    }

    /// The engagement (0 to 100) of `who` in the open talk with `with`; None when there is none.
    pub fn engagement_of(&self, who: PersonId, with: PersonId) -> Option<u8> {
        let i = self.conv_of(who, with)?;
        if self.convs[i].closed { return None; }
        self.convs[i].members.iter().find(|m| m.who == who).map(|m| m.engagement)
    }

    /// A fresh id for a line.
    pub fn fresh_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn set_visitors(&mut self, v: Vec<Stand>) {
        // A traveller keeps the customs of a settlement of its own, not the town's.
        for s in &v {
            if self.variants.is_on() && !self.variants.has(s.who) {
                self.variants.set_origin(s.who, 1 + (s.who.0 % 250) as u8);
            }
        }
        self.visitors = v;
    }

    pub fn visitors(&self) -> &[Stand] {
        &self.visitors
    }

    /// The last few lines said, oldest first, with what became of each for every listener.
    /// Read-only: no decision of the town reads it.
    pub fn recent(&self) -> &[Seen] {
        &self.seen
    }

    /// Turns the residents' tastes on for a world seed, or off.
    pub fn set_tastes(&mut self, tastes: overmind::Tastes) {
        self.tastes = tastes;
    }

    /// The residents' tastes and the gifts read (empty when off).
    pub fn tastes(&self) -> &overmind::Tastes {
        &self.tastes
    }

    /// Chooses the speech system for the lines to come.
    pub fn set_mode(&mut self, mode: SpeechMode) {
        self.mode = mode;
    }

    /// Sets the switches of organic talk (`features.rs`); `Life::set_organic` calls this.
    pub(crate) fn set_organic(&mut self, o: crate::features::Organic) {
        self.organic = o;
        // The graph of the world's concepts is the reader's last resort only with the switch on (`worldgraph`); the reader keeps
        // the switch for the thread it is set on, which is the one the town speaks on.
        self.language.apply(&Switches { worldgraph: Some(o.worldgraph), peel: Some(o.peel), constructions: Some(true), ..Default::default() });
        // so are the words of talk (`peel`), taken off before the line is read (set in the same call). The constructions are the
        // language itself, not a switch: they read a line first, and the older readers only what no construction reads
    }

    /// The switches of organic talk now set.
    pub(crate) fn organic(&self) -> crate::features::Organic {
        self.organic
    }

    /// The last emissions, oldest first (organic mode only; empty in old mode). In no hash.
    pub fn emissions(&self) -> &[SpeechEmission] {
        &self.emissions
    }

    /// What listeners perceived of the last emissions, oldest first (organic mode only). In no hash.
    pub fn heard_log(&self) -> &[HeardSpeech] {
        &self.heard_log
    }

    /// Keeps what the reader got for each line from now on (the dialogue lab), or stops; in no hash.
    pub fn set_lab(&mut self, on: bool) {
        self.lab = on.then(|| Lab { trace_stages: true, ..Lab::default() });
    }

    /// The reads kept since the last call; drained.
    pub fn take_lab(&mut self) -> Vec<ReadTrace> {
        self.lab.as_mut().map(|lab| std::mem::take(&mut lab.reads)).unwrap_or_default()
    }

    pub fn take_deed_trace(&mut self) -> Vec<DeedTrace> {
        self.lab.as_mut().map(|lab| std::mem::take(&mut lab.deeds)).unwrap_or_default()
    }

    pub(crate) fn set_family_modes(&mut self, modes: FamilyModes) {
        self.family_modes = modes;
        if let Some(lab) = &mut self.lab {
            lab.trace_families = true;
        }
    }

    pub(crate) fn take_family_trace(&mut self) -> Vec<FamilyTrace> {
        self.lab.as_mut().map(|lab| std::mem::take(&mut lab.families)).unwrap_or_default()
    }

    /// The stages of the last reply made, once; drained. Kept only in the lab, with the family trace on.
    pub(crate) fn take_trace(&mut self) -> Option<crate::trace::Trace> {
        let traces = &mut self.lab.as_mut()?.traces;
        let last = traces.pop_back().map(|(_, _, _, trace)| trace);
        traces.clear();
        last
    }

    pub(crate) fn take_trace_for(&mut self, line: u64, listener: PersonId, speaker: PersonId) -> Option<crate::trace::Trace> {
        let traces = &mut self.lab.as_mut()?.traces;
        let key = (line, listener, speaker);
        let index = traces.iter().rposition(|(id, to, from, _)| (*id, *to, *from) == key)?;
        traces.remove(index).map(|(_, _, _, trace)| trace)
    }

    pub(crate) fn take_binding_for(&mut self, line: u64, listener: PersonId, speaker: PersonId) -> Option<String> {
        let binds = &mut self.lab.as_mut()?.binds;
        let index = binds.iter().rposition(|b| (b.line, b.listener, b.speaker) == (line, listener, speaker))?;
        Some(format!("{:?}", binds.remove(index).why))
    }

    /// The thread between two people as it stands: referents, the last reading, the mentions
    /// (newest first) and whether it is closed. None when they have none (never met, or stale).
    /// Whether this pair has a delivered repair request that can take a completion.
    pub fn has_open_question(&self, listener: PersonId, speaker: PersonId) -> bool {
        self.conv_of(listener, speaker).map(|index| &self.convs[index])
            .filter(|conversation| !conversation.closed)
            .and_then(|conversation| conversation.clarification.as_ref())
            .is_some_and(|repair| repair.listener == listener && repair.player == speaker)
    }

    pub fn thread_of(&self, a: PersonId, b: PersonId) -> Option<(Vec<Referent>, Option<Utterance>, Vec<lingua::mentions::Mention>, bool)> {
        let i = self.conv_of(a, b)?;
        let c = &self.convs[i];
        Some((c.refs.clone(), c.last.clone(), c.mentions.clone(), c.closed))
    }

    /// Keeps the rows of the lines said from now on (3S9), or stops.
    pub fn set_keep_said(&mut self, on: bool) {
        self.keep_said = on;
        if !on {
            self.said_rows.clear();
        }
    }

    pub(crate) fn keeps_said(&self) -> bool { self.keep_said }

    /// Keeps the record of one line said, when records are asked for.
    pub(crate) fn keep_said_row(&mut self, record: crate::said_record::SaidRecord) {
        if self.keep_said {
            self.said_rows.push(record.encode());
        }
    }

    /// The rows kept since the last call.
    pub fn take_said_rows(&mut self) -> Vec<String> { std::mem::take(&mut self.said_rows) }

    /// How many emissions and how many deliveries were ever made, however many the bounded
    /// logs still hold. Read-only, in no hash.
    pub fn totals(&self) -> (u64, u64) {
        self.totals
    }

    /// The floor of the local groups: turns, credit, joins and leaves, roles.
    pub fn floor(&self) -> &crate::floor::Floor {
        &self.floor
    }

    pub(crate) fn floor_mut(&mut self) -> &mut crate::floor::Floor {
        &mut self.floor
    }

    /// What the motive rules remember and have counted.
    pub fn motives(&self) -> &Motives {
        &self.motives
    }

    pub(crate) fn motives_mut(&mut self) -> &mut Motives {
        &mut self.motives
    }

    /// Names the motive of the next line said; its emission records it.
    pub(crate) fn set_next_motive(&mut self, m: Motive) {
        self.next_motive = Some(m);
    }

    /// Records the one emission of a line.
    pub(super) fn emit(&mut self, u: &Utter, now: GameTime, resident: bool, group: Option<u32>) {
        let motive = self.next_motive.take();
        self.motives.count(resident, motive);
        let surface: String = u.text.chars().take(organic::SURFACE_MAX).collect();
        let words = u.text.split_whitespace().count() as u32;
        self.emissions.push(SpeechEmission {
            id: SpeechId(u.id),
            speaker: u.speaker,
            target: u.to.map_or(group.map_or(SpeechTarget::Open, SpeechTarget::Group), SpeechTarget::Person),
            at: now,
            place: organic::SpeechPlace { tile: u.from.tile(), room: u.from.place, level: u.from.level },
            surface,
            volume: u.volume,
            duration: (words / 2).max(1),
            motive,
        });
        self.totals.0 += 1;
        if self.emissions.len() > LOG {
            self.emissions.remove(0);
        }
    }

    pub(super) fn log_heard(&mut self, h: HeardSpeech) {
        self.heard_log.push(h);
        self.totals.1 += 1;
        if self.heard_log.len() > LOG {
            self.heard_log.remove(0);
        }
    }

    /// Replies spoken since the last call, with who heard them.
    pub fn take_outbox(&mut self) -> Vec<(Spoken, Vec<Delivery>)> {
        std::mem::take(&mut self.outbox)
    }

    /// The terms of requests said in talk since the last call: (operation id, taker, the one asked, deed).
    /// The receipts stay `Queued` until the caller reports each with `settle_terms`.
    pub(crate) fn take_taken_up(&mut self) -> Vec<(OrderId, PersonId, PersonId, Deed)> {
        std::mem::take(&mut self.taken_up)
    }

    /// Whether what is promised in talk binds (the `norms` switch, organic mode only).
    pub(crate) fn norms_on(&self) -> bool {
        self.mode == SpeechMode::Organic && self.organic.norms
    }

    /// The duties made in talk; empty with the switch off.
    pub(crate) fn duties(&self) -> &crate::norms::Duties {
        &self.duties
    }

    pub(crate) fn duties_mut(&mut self) -> &mut crate::norms::Duties {
        &mut self.duties
    }

    /// A resident keeps in memory that they posted (or backed) a notice (packet Z3; the caller checks the switch).
    pub(crate) fn remember_post(&mut self, who: PersonId, now: GameTime, world: &world::World) {
        let profile = world.people.get(who.index()).map_or_else(crate::memory::Profile::plain, crate::memory::Profile::of);
        if let Some(record) = crate::memory::posted(who, Self::memory_when(now), &profile) {
            self.memory.note(who, record);
        }
    }

    /// Asks that a bond between two be moved when the tick next drains the queue (`Life::chat_tick`).
    #[allow(dead_code)]
    pub(crate) fn note_bond(&mut self, from: PersonId, to: PersonId, familiarity: i16, liking: i16, trust: i16) {
        self.bonds.push((from, to, familiarity, liking, trust));
    }

    /// The gifts of meat accepted in talk since the last call: (giver, taker).
    /// The orders are left unsettled (`Queued`); the game uses `take_meat_orders` and settles each.
    pub(crate) fn take_meat(&mut self) -> Vec<(PersonId, PersonId)> {
        std::mem::take(&mut self.meat).into_iter().map(|o| (o.giver, o.taker)).collect()
    }

    /// The gifts of meat accepted in talk since the last call, with their operation ids.
    pub(crate) fn take_meat_orders(&mut self) -> Vec<MeatOrder> {
        std::mem::take(&mut self.meat)
    }

    /// The outcome of a receipt, for tests and the lab.
    pub fn receipt(&self, id: OrderId) -> Option<&DeedTrace> {
        self.receipts.get(&id)
    }

    /// The bonds asked to move since the last call.
    pub(crate) fn take_bonds(&mut self) -> Vec<(PersonId, PersonId, i16, i16, i16)> {
        std::mem::take(&mut self.bonds)
    }

    /// The affronts and kindnesses taken since the last call.
    pub(crate) fn take_slights(&mut self) -> Vec<crate::slight::Felt> {
        std::mem::take(&mut self.slights)
    }

    /// Whether `me` has turned away from `visitor`.
    pub fn shuns(&self, me: PersonId, visitor: PersonId, now: GameTime) -> bool {
        self.organic.turns && self.turns.shuns(me, visitor, now)
    }

    /// The last claim `speaker` made that `listener` kept.
    pub(crate) fn last_claim(&self, listener: PersonId, speaker: PersonId) -> Option<&crate::hear::Heard> {
        self.last_claim.get(&(listener.0, speaker.0))
    }

    /// Whether `who` promised not to pass the claim on: the one told them, or a fuller or barer form of it.
    pub(crate) fn keeps_secret(&self, who: PersonId, claim: &know::claim::Claim) -> bool {
        self.secrets.iter().any(|((by, _), kept)| *by == who.0 && (kept == claim || kept.covers(claim) || claim.covers(kept)))
    }

    /// The residents who just said a leave-taking, to be sent on their way (packet OP; empty with `turns` off).
    pub(crate) fn take_gone(&mut self) -> Vec<(PersonId, lingua::response::Leaving)> {
        self.turns.take_gone()
    }

    /// What the residents owe in turns (empty unless `turns` is on).
    #[cfg(test)]
    pub(crate) fn turns(&self) -> &crate::turns::Turns {
        &self.turns
    }

    #[cfg(test)]
    pub(crate) fn turns_mut(&mut self) -> &mut crate::turns::Turns {
        &mut self.turns
    }

    /// What residents remember of their talks (empty unless `episodes` is on).
    #[cfg(test)]
    pub(crate) fn episodes(&self) -> &crate::episodes::Episodes {
        &self.episodes
    }

    /// A talk that is over (stale, closed or replaced) becomes an episode of each resident who spoke in it.
    pub(super) fn settle_episodes(&mut self, now: GameTime) {
        if self.organic.episodes {
            let live: Vec<(u32, bool)> = self.convs.iter().map(|c| (c.id, c.closed)).collect();
            self.episodes.settle(&live, now);
        }
    }

    pub(super) fn note_history(&mut self, u: &Utter, now: GameTime) {
        self.history.push((u.id, u.speaker, now));
        if self.history.len() > HISTORY {
            self.history.remove(0);
        }
    }

    /// A line is said. Returns, for every other body, what became of it.
    pub fn say(&mut self, u: Utter, now: GameTime, g: &Ground) -> Vec<Delivery> {
        self.say_with(u, now, g, None)
    }

    /// As `say`, with the minds of the residents: the one who would answer lets their own mind
    /// weigh whether to, and how fast.
    pub fn say_with(&mut self, u: Utter, now: GameTime, g: &Ground, minds: Option<&mut Minds>) -> Vec<Delivery> {
        self.used = true;
        self.next_id = self.next_id.max(u.id + 1);
        self.route(u, now, g, true, minds)
    }

    /// What residents hold of the player's claims about themself.
    pub fn facts(&self) -> &crate::player_facts::PlayerFacts {
        &self.facts
    }

    pub(crate) fn facts_mut(&mut self) -> &mut crate::player_facts::PlayerFacts {
        &mut self.facts
    }

    /// The claims taken in from the player's lines of the last routing, for the listeners' memories; drained.
    pub fn take_heard(&mut self) -> Vec<(PersonId, crate::hear::Heard)> {
        std::mem::take(&mut self.heard)
    }

    /// The claims a listener holds surer since the last call: their teller said they saw it ("I saw it with my own eyes.").
    pub fn take_surer(&mut self) -> Vec<(PersonId, crate::hear::Heard)> {
        std::mem::take(&mut self.surer)
    }

    /// Shows the talk the orders and tasks of the town, which the game keeps. What a resident tells of them is only
    /// what the record says it was told.
    pub(crate) fn show_chain(&mut self, chain: &crate::chain::Chain) {
        self.chain = Some(Box::new(chain.clone()));
    }

    /// Shows the talk the work the town offers, as one list; the replies about work read it.
    pub(crate) fn set_offers(&mut self, offers: Vec<crate::opportunity::Opportunity>) {
        if self.offers != offers {
            self.offers = offers;
        }
    }

    /// Who takes back, for which listener, what it told last, from the last routing; drained.
    pub(crate) fn take_withdrawn(&mut self) -> Vec<(PersonId, PersonId)> {
        std::mem::take(&mut self.withdrawn)
    }

    /// What `listener` made of the line just routed: stored, or refused with the reason. None when they did
    /// not take it in (not attended, blurred, ignored, or not clear).
    pub fn kept_of(&self, listener: PersonId) -> Option<Kept> {
        self.kept.iter().rev().find(|(w, _)| *w == listener).map(|(_, k)| k.clone())
    }
}
