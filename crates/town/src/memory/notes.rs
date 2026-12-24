//! Noting a record in a memory, and consolidating the old ones.

use super::*;

impl Memory {
    /// Keep a bounded record of places actually reached, using the simulation
    /// instant even when a driver drains several happenings at once.
    pub(crate) fn note_arrival(&mut self, who: PersonId, place: PlaceId, at: GameTime, profile: &Profile) {
        const KEEP_ARRIVALS: usize = 32;
        let Some(concept) = lingua::mcl::legend::concept("Arrive") else { return };
        let when = When { day: at.day() as u32, minute: (at.second_of_day() / 60) as u16 };
        let mut key = *b"arrival\0\0\0\0\0\0\0\0\0\0\0\0";
        key[7..15].copy_from_slice(&at.0.to_le_bytes());
        key[15..].copy_from_slice(&place.0.to_le_bytes());
        let msg = Message {
            act: Act::Assert,
            speaker: Ent::Person(who.0),
            addressee: Ent::Addressee,
            certainty: Certainty::Sure,
            source: Source::Did,
            nodes: vec![
                Node::Ev {
                    concept,
                    roles: vec![(Role::Agent, NodeId(1)), (Role::Goal, NodeId(2)), (Role::Time, NodeId(3))],
                    attrs: Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE },
                },
                Node::En(Ent::Person(who.0)),
                Node::En(Ent::Place(place.0)),
                Node::Nu { n: when.day, coins: false },
            ],
            names: Vec::new(),
        };
        debug_assert!(msg.validate().is_ok());
        let mem = record(Kind::Deed, &key, when, 1, 100, Ev::Did, profile, msg);
        let mine = self.by.entry(who.0).or_default();
        if mine.contains_key(&mem.fp) {
            return;
        }
        mine.insert(mem.fp, mem);

        let arrivals = mine.values().filter(|m| {
            m.kind == Kind::Deed && m.ev == Ev::Did && root(&m.msg).is_some_and(|(verb, _)| verb == concept)
        });
        if arrivals.clone().count() <= KEEP_ARRIVALS {
            return;
        }
        if let Some(oldest) = arrivals.min_by_key(|m| (m.day, m.last, m.fp)).map(|m| m.fp) {
            mine.remove(&oldest);
        }
    }

    /// What `who` did with its own hands in the day's pass of the town: `verb` (a legend name) of `qty` of `item`.
    /// One record for each verb and thing of a day. The pass gives no hour of the work itself, only its own, so a
    /// question about the hour has the day for an answer. The newest are kept.
    pub(crate) fn note_work(&mut self, who: PersonId, verb: &str, item: &str, qty: u16, when: When, profile: &Profile) {
        const KEEP_WORK: usize = 32;
        let text = format!(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {verb} agent:n1 theme:n2 t:past a:done | n1 En P{} | n2 En D {item} x{qty}",
            who.0
        );
        let Some(msg) = parsed(&text) else { return };
        let mut key = b"work\0".to_vec();
        key.extend_from_slice(verb.as_bytes());
        key.push(0);
        key.extend_from_slice(item.as_bytes());
        let mem = record(Kind::Deed, &key, when, 1, 100, Ev::Did, profile, msg);
        let mine = self.by.entry(who.0).or_default();
        mine.entry(mem.fp).or_insert(mem);
        let worked = mine.values().filter(|m| own_work(m));
        if worked.clone().count() <= KEEP_WORK {
            return;
        }
        if let Some(oldest) = worked.min_by_key(|m| (m.day, m.last, m.fp)).map(|m| m.fp) {
            mine.remove(&oldest);
        }
    }

    /// Keeps the outcome of a settled promise (`outcome`): one record per promise, so a second settlement of the same
    /// promise leaves the memory exactly as it was. It changes no other record and gives no count to any total.
    pub(crate) fn note_outcome(&mut self, who: PersonId, m: Mem) {
        self.by.entry(who.0).or_default().entry(m.fp).or_insert(m);
    }

    /// A known occurrence contributes at most one direct record per participant or observer.
    pub(crate) fn note_deed(&mut self, who: PersonId, id: EventId, when: When, profile: &Profile, ev: Ev, msg: Message) {
        debug_assert!(matches!(ev, Ev::Did | Ev::Got | Ev::Saw));
        // A record that would not validate on reload is not kept, so a saved file always loads again.
        if msg.validate().is_err() {
            return;
        }
        let mut key = *b"event\0\0\0\0";
        key[5..].copy_from_slice(&id.0.to_le_bytes());
        let mem = record(Kind::Deed, &key, when, 1, 100, ev, profile, msg);
        self.by.entry(who.0).or_default().entry(mem.fp).or_insert(mem);
    }

    /// Notes a record for `who`. A new fingerprint stores it (`n` at least 1). A repeat sets `last`, adds to `n`
    /// (saturating) and keeps the higher clarity; a trade adds the quantity and the coins, a talk or a move takes the
    /// newer message.
    pub fn note(&mut self, who: PersonId, mut m: Mem) {
        let mine = self.by.entry(who.0).or_default();
        // Existing files use the undirected day/item key. Keep it for the first
        // direction, and separate a reverse transaction instead of adding it.
        if m.kind == Kind::Trade && mine.get(&m.fp).is_some_and(|e| e.ev != m.ev) {
            let mut key = b"\0reverse\0".to_vec();
            key.extend_from_slice(&m.fp.to_le_bytes());
            m.fp = fingerprint(Kind::Trade, m.day, &key);
        }
        match mine.get_mut(&m.fp) {
            None => {
                let mut m = m;
                m.n = m.n.max(1);
                mine.insert(m.fp, m);
            }
            Some(e) => {
                // The minute of the topic held, before this record (`last` unless a later talk had none).
                let held_at = self.topic_at.get(&who.0).and_then(|t| t.get(&e.fp)).copied().unwrap_or(e.last);
                e.first = e.first.min(m.first);
                e.last = e.last.max(m.last);
                e.n = e.n.saturating_add(m.n);
                e.clarity = e.clarity.max(m.clarity);
                match e.kind {
                    Kind::Trade => e.msg = trade_sum(&e.msg, &m.msg),
                    // A talk keeps the topic of its latest minute that has one, in whatever order the lines come (a tie
                    // goes to the one noted last). A line without a topic keeps the topic already held. The minute of the
                    // topic is kept apart from `last` only while they differ.
                    Kind::Talk => {
                        let took = has_topic(&m.msg) && (!has_topic(&e.msg) || m.last >= held_at);
                        let topic_at = if took { m.last } else { held_at };
                        if took || !has_topic(&e.msg) {
                            e.msg = m.msg;
                        }
                        let minutes = self.topic_at.entry(who.0).or_default();
                        if has_topic(&e.msg) && topic_at != e.last {
                            minutes.insert(e.fp, topic_at);
                        } else {
                            minutes.remove(&e.fp);
                        }
                    }
                    Kind::Move => e.msg = m.msg,
                    Kind::Decision => {
                        e.msg = m.msg;
                        e.why = m.why;
                    }
                    _ => {}
                }
            }
        }
    }

    /// The tidying of a night (docs/lingua.md 22.16): among the records of `who` two days old or more, those of one kind,
    /// one way of knowing, one other person, one event and one place, on three or more days, become one `Summary` that
    /// says it as a habit ("you come every morning"), its `n` the number of records that repeat. A source record more than seven days
    /// old of such a group is dropped. A group that has its summary already only raises its count. Returns the summaries
    /// made. The order is that of the fingerprints, so the same records give the same result.
    pub fn consolidate(&mut self, who: PersonId, today: u32, p: &Profile) -> u32 {
        let Some(mine) = self.by.get_mut(&who.0) else { return 0 };
        let mut groups: BTreeMap<(u8, u8, u32, u16, u32), Vec<u64>> = BTreeMap::new();
        for m in mine.values() {
            if !matches!(m.kind, Kind::Sight | Kind::Talk | Kind::Trade | Kind::Deed) || today.saturating_sub(m.day) < 2 {
                continue;
            }
            let event = root(&m.msg).map_or(u16::MAX, |(c, _)| c.0);
            let key = (m.kind as u8, m.ev as u8, other_of(&m.msg, who.0), event, place_of(&m.msg).unwrap_or(OUTDOORS));
            groups.entry(key).or_default().push(m.fp);
        }
        let mut made = 0;
        for (key, fps) in groups {
            if fps.len() < 3 {
                continue;
            }
            let summary = {
                let sources: Vec<&Mem> = fps.iter().filter_map(|fp| mine.get(fp)).collect();
                let Some(newest) = sources.iter().copied().max_by_key(|m| (m.day, m.last, m.fp)) else { continue };
                let Some(msg) = habit_of(&newest.msg) else { continue };
                let mut bytes = b"habit\0".to_vec();
                bytes.extend_from_slice(&[key.0, key.1]);
                bytes.extend_from_slice(&key.2.to_le_bytes());
                bytes.extend_from_slice(&key.3.to_le_bytes());
                bytes.extend_from_slice(&key.4.to_le_bytes());
                Mem {
                    kind: Kind::Summary,
                    fp: fingerprint(Kind::Summary, 0, &bytes),
                    day: newest.day,
                    first: newest.first,
                    last: newest.last,
                    n: u16::try_from(sources.len()).unwrap_or(u16::MAX),
                    // A habit weighs no less than the strongest of the times it sums up.
                    strength: sources.iter().map(|m| m.strength).fold(p.gain[Kind::Summary as usize], |a, b| a.max(b)),
                    clarity: sources.iter().map(|m| m.clarity).max().unwrap_or(100),
                    ev: newest.ev,
                    from: None,
                    msg,
                    why: None,
                }
            };
            let old: Vec<u64> = fps.iter().copied().filter(|fp| mine.get(fp).is_some_and(|m| today.saturating_sub(m.day) > 7)).collect();
            match mine.get_mut(&summary.fp) {
                Some(e) => {
                    e.n = e.n.max(summary.n);
                    if (summary.day, summary.last) > (e.day, e.last) {
                        e.day = summary.day;
                        e.first = summary.first;
                        e.last = summary.last;
                    }
                }
                None => {
                    mine.insert(summary.fp, summary);
                    made += 1;
                }
            }
            for fp in old {
                mine.remove(&fp);
                if let Some(minutes) = self.topic_at.get_mut(&who.0) {
                    minutes.remove(&fp);
                }
            }
        }
        made
    }
}
