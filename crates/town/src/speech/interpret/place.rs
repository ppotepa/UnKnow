//! Forms about places: residence, work and its sites, routes and "where". Split out of `interpret_one` by whole match arms (card D08); the arms keep their order.

use super::*;

/// A place the reader left open ("there": the place given) is the place last spoken of: the anchor's place, bound by its id so
/// that every answer about a place takes it as it takes one named.
pub(super) fn bind_open_place(a: &mut Analysis, id: u32) {
    let bind = |arg: &mut Arg| {
        if let Arg::Thing { concept: Concept::Place, det: lingua::marks::Det::The, referent: referent @ None } = arg {
            *referent = Some(id);
        }
    };
    let content = |u: &mut lingua::speech_plan::Utterance| {
        if let Some(c) = &mut u.content {
            for arg in [&mut c.agent, &mut c.patient, &mut c.thing, &mut c.owner, &mut c.place] {
                bind(arg);
            }
        }
    };
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()).chain(a.alternatives.iter_mut()) {
        content(&mut r.utt);
    }
}

/// How many lines ago a place may have been spoken of and still be the one "it" is about: the resident's last line or the
/// question before it. "there" points at the place named last, however long ago in this talk.
const STILL_SPOKEN_OF: u8 = 1;

/// Whether the line points at a place already given ("there").
fn points_there(a: &Analysis) -> bool {
    use lingua::mcl::{Ent, Node};
    message(a).is_some_and(|m| m.nodes.iter().any(|n| matches!(n,
        Node::En(Ent::Desc { concept, given: true, .. }) if *concept == Concept::Place.mcl())))
}

impl OneTurn<'_> {
    /// The place a form about "it" or "there" leans on: the anchor's, and where the last answer left none ("It is near."), the
    /// one place the last lines spoke of.
    fn place_anchor(&self, a: &Analysis) -> Anchor {
        let last = self.anchored(a);
        if last.site().is_some() || self.attention(a) < TRACK_REFERENCE { return last; }
        self.spoken_place(points_there(a)).unwrap_or(last)
    }

    fn spoken_place(&self, there: bool) -> Option<Anchor> {
        let world = &self.g.sim.world().places;
        // The place a record is of, by id or by name; a name that is no place of the world is passed over.
        let place = |m: &lingua::mentions::Mention| {
            if m.kind != lingua::mentions::Kind::Place || (!there && m.ago > STILL_SPOKEN_OF) { return None; }
            let known = match (m.id, &m.name) {
                (Some(id), _) => world.iter().find(|p| p.id.0 == id),
                (None, Some(name)) => world.iter().find(|p| p.name.eq_ignore_ascii_case(name)),
                _ => None,
            };
            let destination = known.map(|p| crate::concepts::eng_of_place_kind(p.kind)).or((m.concept != Concept::Place).then_some(m.concept))?;
            Some((m.ago, destination, known.map(|p| p.id.0)))
        };
        let mut places = self.cx.mentions.iter().filter_map(place);
        let (ago, destination, id) = places.next()?;
        if places.any(|(other, kind, at)| other == ago && (kind, at) != (destination, id)) { return None; }
        Some(Anchor::Place { destination, query: Route::Location, id })
    }

    pub(super) fn place_form(&self, form: Form, analysis: Analysis, source: &mut Source) -> (Analysis, Dialogue) {
        let OneTurn { current, listener, u, g, now, addressed, native, local_site, .. } = *self;
        let attention = |a: &Analysis| self.attention(a);
        let bind = |a: &Analysis| self.place_anchor(a);
        match form {
            Form::Residence(reference) => {
                use dialogue::Residence;
                let resident = g.sim.world().people.get(listener.index());
                let place = match reference {
                    Residence::Where => None,
                    Residence::Here => g.stands.iter().find(|s| s.who == u.speaker).and_then(|s| s.place),
                    Residence::There => match bind(&analysis) {
                        Anchor::Address(Concept::Work) => resident.map(|p| p.work),
                        Anchor::Address(Concept::Home) => resident.map(|p| p.home),
                        last => last.site().and_then(|site| {
                            let a = crate::answers::place::Ask { me: listener, asker: u.speaker, now, reg: Register::Plain, g };
                            crate::answers::place::route(&a, site, false).map(|p| p.id)
                        }),
                    },
                }.map(|id| id.0);
                if reference != Residence::Where && place.is_none() {
                    (lingua::voice::fragment(), Dialogue::WhichPlace)
                } else { (self.chat.tongue().move_residence(place), Dialogue::Residence(place)) }
            }
            Form::Work(dialogue::Work::Open(None)) => {
                let anchor = bind(&analysis);
                let query = dialogue::Work::Open(anchor.site());
                (self.chat.tongue().move_work(query), Dialogue::Work(query, anchor.site_id()))
            }
            Form::NamedWork { label, query } => {
                let a = crate::answers::place::Ask { me: listener, asker: u.speaker, g, now, reg: Register::Plain };
                let mut sites = crate::answers::place::known_places(&a).into_iter().filter(|id|
                    g.sim.world().places.get(id.index()).is_some_and(|p| p.name.eq_ignore_ascii_case(&label)));
                let site = sites.next().filter(|_| sites.next().is_none()).map(|id| id.0);
                (self.chat.tongue().move_work_about(query, Some(label)), Dialogue::Work(query, site))
            }
            Form::Work(dialogue::Work::Hours { place: None, when }) => {
                let query = dialogue::Work::Hours { place: Some(Concept::Work), when };
                (self.chat.tongue().move_work(query), Dialogue::Work(query, None))
            }
            Form::Work(query) => (self.chat.tongue().move_work(query), Dialogue::Work(query, None)),
            Form::SiteOwner => {
                let anchor = local_site.unwrap_or_else(|| bind(&analysis));
                if let Some(place) = anchor.site() {
                    let query = dialogue::Work::Owner(place);
                    (self.chat.tongue().move_work(query), Dialogue::Work(query, anchor.site_id()))
                } else {
                    *source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
            }
            Form::SiteHours(when) => {
                let anchor = local_site.unwrap_or_else(|| bind(&analysis));
                match anchor.site() {
                    Some(place) => {
                        let query = dialogue::Work::Hours { place: Some(place), when };
                        let bound = if native && local_site.is_some() { analysis } else { self.chat.tongue().move_work(query) };
                        (bound, Dialogue::Work(query, anchor.site_id()))
                    }
                    None => (lingua::voice::fragment(), Dialogue::WhichPlace),
                }
            }
            Form::Route { query, destination } => {
                // "there" read as a place with no kind names none: the place of the talk is meant.
                let destination = destination.filter(|&d| d != Concept::Place);
                let projected_local = native && local_site.is_some() && destination.is_none() && query != Route::Continue;
                // "And then?" goes on with the question of the anchor; a place alone has none
                let anchor = local_site.unwrap_or_else(|| if query == Route::Continue { self.anchored(&analysis) } else { bind(&analysis) });
                let last = match anchor {
                    Anchor::Place { destination, query, .. } => Some((destination, Some(query))),
                    Anchor::Work(work, _) => work.site().map(|place| (place, None)),
                    _ => None,
                };
                let kind = if query == Route::Continue { last.and_then(|(_, q)| q) } else { Some(query) };
                // "How far is it?" is about the very place last spoken of, not the nearest of its kind.
                let exact = match anchor {
                    Anchor::Place { id, .. } if destination.is_none() => id,
                    _ => None,
                };
                match (kind, destination.or_else(|| last.map(|(place, _)| place))) {
                    (Some(query), Some(destination)) =>
                        (if projected_local { analysis } else { self.chat.tongue().move_route(query, destination) }, match exact {
                            Some(id) => Dialogue::Site { id, kind: destination, query },
                            None => Dialogue::Route { destination, query },
                        }),
                    (None, Some(destination)) if matches!(anchor, Anchor::Work(..)) => {
                        let Anchor::Work(work, _) = anchor else { unreachable!() };
                        let query = work.about(destination).expect("a workplace question with a site");
                        (self.chat.tongue().move_work(query), Dialogue::Work(query, None))
                    }
                    (None, _) => {
                        *source = Source::Direct;
                        (analysis, Dialogue::Ordinary)
                    }
                    _ => (lingua::voice::fragment(), Dialogue::WhichPlace),
                }
            }
            Form::Where => {
                let topic = current.and_then(|c| c.location_topic(listener, u.speaker));
                let work = self.chat.tongue().move_work_location();
                let world = g.sim.world();
                match topic {
                    Some(LocationTopic::OwnWork(place)) if addressed && attention(&work) >= TRACK_REFERENCE &&
                        world.people.get(listener.index()).is_some_and(|p| p.work == place) &&
                        !matches!(world.place(place).kind, world::PlaceKind::Home | world::PlaceKind::Farm) => {
                        *source = Source::PrecedingTopic;
                        (work, Dialogue::Ordinary)
                    }
                    _ => {
                        *source = Source::Direct;
                        (analysis, Dialogue::Ordinary)
                    }
                }
            }
            _ => unreachable!("routed to its own family of forms"),
        }
    }
}
