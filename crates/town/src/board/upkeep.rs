//! Keeping the board in line with its drafts: put up, take down, read.

use super::*;

impl Life {
    /// Brings the board to a list of drafts: an entry whose source is not
    /// among them comes down, a draft whose source is not up goes up, and a
    /// request whose backers changed is written again in place.
    pub(super) fn reconcile(&mut self, drafts: Vec<Draft>, cx: &mut Ctx) {
        let mut k = 0;
        while k < cx.board.notes.len() {
            if drafts.iter().any(|d| d.source == cx.board.notes[k].source) {
                k += 1;
            } else {
                self.take_down(k, cx);
            }
        }
        for d in drafts {
            match cx.board.notes.iter_mut().find(|n| n.source == d.source) {
                Some(n) => {
                    // News keeps the words it went up with; the rest follow what changed.
                    if n.section != Section::News {
                        (n.text, n.reward, n.backers) = (d.text, d.reward, d.backers);
                    }
                }
                None => self.put_up(d, cx),
            }
        }
    }

    /// Puts one entry up at the end of its section and reports it.
    pub(crate) fn put_up(&mut self, d: Draft, cx: &mut Ctx) {
        let id = cx.board.next;
        cx.board.next += 1;
        let day = cx.sim.now().day() as u32;
        let place = d.author.and_then(|a| self.place_of(a, cx.sim));
        let note = Note { id, section: d.section, source: d.source, claim: d.claim, text: d.text, read: false, author: d.author, backers: d.backers, reward: d.reward, day };
        let at = cx.board.notes.iter().rposition(|n| n.section <= note.section).map_or(0, |i| i + 1);
        let what = What::Entry { id, section: note.section, claim: note.claim.clone(), author: note.author, backers: note.backers.clone(), reward: note.reward, text: note.text.clone() };
        cx.board.notes.insert(at, note);
        self.note(place, what, d.cause);
    }

    /// Takes one entry down, by its index, and reports why.
    pub(crate) fn take_down(&mut self, k: usize, cx: &mut Ctx) {
        let note = cx.board.notes.remove(k);
        let (why, cause) = self.why_down(&note, cx);
        self.note(None, What::Down { id: note.id, why }, [Cause::Board(note.id), cause]);
    }

    /// Why an entry came down, in a word, and what it follows from.
    pub(super) fn why_down(&self, n: &Note, cx: &Ctx) -> (&'static str, Cause) {
        let killed = |b| Cause::Claim(Box::new(killed_beast(b)));
        match n.source {
            Source::Town(Notice::Trouble { .. }) if cx.sim.trouble().is_none() => ("ended", killed(world::beast::BOAR)),
            Source::Town(_) => ("old", Cause::Snap),
            Source::Warning(_) => ("expired", Cause::Snap),
            Source::Request(id) => match self.request(id) {
                Some(r) if r.done.is_some() => ("done", r.done.map_or(Cause::None, Cause::Mark)),
                Some(r) => ("ended", killed(beast_of(&r.want))),
                None => ("ended", Cause::Snap),
            },
            Source::Hands(..) => ("back", Cause::Snap),
            Source::Help(..) => ("over", Cause::Snap),
            Source::Sells(..) => ("sold", Cause::Snap),
            Source::Lacks(..) => ("stocked", Cause::Snap),
        }
    }

    /// True when the cause of an entry is gone now: the trouble over, a
    /// request done, or its beast dead with nobody who agreed to do it, goods sold out or come in, a worker
    /// back, an offer carried out or given up.
    pub(super) fn gone(&self, n: &Note, cx: &Ctx) -> bool {
        match n.source {
            Source::Town(Notice::Trouble { .. }) => cx.sim.trouble().is_none(),
            Source::Request(id) => self.request(id).is_none_or(|r| !r.open() || (r.beast_gone(cx.sim) && !r.terms.iter().any(|t| t.answer == Answer::Agree))),
            Source::Sells(place) => selling(cx.soc, &keepers_at(cx.sim.world(), cx.soc, place)).is_empty(),
            Source::Lacks(place, item) => keepers_at(cx.sim.world(), cx.soc, place).iter().any(|k| cx.soc.goods[k.index()].count(item) > 0),
            Source::Hands(place, who) => !cx.sim.avoids(who, place),
            Source::Help(who, mark) => !self.plans[who.index()].iter().any(|p| p.mark == mark),
            Source::Town(_) | Source::Warning(_) => false,
        }
    }

    /// Takes down every entry whose cause is gone; cheap, called every tick.
    pub(crate) fn check_board(&mut self, cx: &mut Ctx) {
        let mut k = 0;
        while k < cx.board.notes.len() {
            if self.gone(&cx.board.notes[k], cx) {
                self.take_down(k, cx);
            } else {
                k += 1;
            }
        }
    }

    /// Some of the town read the board in the morning: more of those with a
    /// good Read skill. Each reader reads the news, the work and the requests
    /// (goods are learnt at the stall), believes each entry or not, the
    /// open-minded more readily, and weighs what is new to them.
    pub(crate) fn readers(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let day = now.day();
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            let persona = cx.soc.people[i];
            let reads = 30 + persona.sheet.skill(Skill::Read) / 2;
            if !chance(self.seed, stream::TALK, i as u64, BOARD, day, Unit::from_percent(reads.min(90))) {
                continue;
            }
            let open = (persona.temperament.openness.0 as u32 * 40 / 65535) as u8;
            let place = self.place_of(who, cx.sim);
            let read = self.note(place, What::Read { who, entries: cx.board.notes.len() }, [Cause::Board(cx.board.notes.first().map_or(0, |n| n.id)), Cause::None]);
            let entries: Vec<(u32, Claim)> = cx.board.notes.iter().filter(|n| n.section != Section::Goods).filter_map(|n| n.claim.clone().map(|c| (n.id, c))).collect();
            for (k, (id, claim)) in entries.into_iter().enumerate() {
                let believes = chance(self.seed, stream::TALK, i as u64, BOARD + 1 + k as u64, day, Unit::from_percent(45 + open));
                if believes && cx.soc.minds.held(who, &claim).is_none() {
                    let held = Held { claim: claim.clone(), confidence: Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
                    cx.soc.minds.learn_held(who, held);
                    let how = format!("from:board entry:e{id}");
                    self.note(place, What::Learnt { who, claim: claim.clone(), whole: None, how }, [Cause::Mark(read), Cause::Board(id)]);
                    self.weigh(who, &claim, cx);
                }
            }
        }
    }
}
