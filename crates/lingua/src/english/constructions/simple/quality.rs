//! The quality a node is said with: an adjective, or the noun of a feeling.

use super::*;

impl<'a> B<'a> {
    /// A quality of the subject, as a complement.
    pub(super) fn quality(&self, id: NodeId, feel: bool, definite: bool) -> Result<Option<Arg>, Gap> {
        match self.node(id) {
            Some(Node::En(Ent::Asked)) => Ok(Some(placeholder())),
            Some(Node::En(Ent::Unknown)) | Some(Node::Nx { .. }) => Ok(None),
            // "The inn is The Ember Plow.": what a place is called.
            Some(Node::En(Ent::Name(k))) => {
                let name = self.m.names.get(*k as usize).ok_or(Gap::Unsupported("a name that the message does not carry"))?;
                Ok(Some(Arg::Noun(NounGroup {
                    det: Det::None,
                    adjectives: Vec::new(),
                    head: NounHead::Name(name.clone()),
                    number: Number::Singular,
                    quantity: None,
                    of: None,
                    relative: None,
                    and: None,
                })))
            }
            // What a thing is: one of a kind of the legend, or one of an entry of the world's files.
            Some(Node::En(Ent::Kind(c))) => Ok(Some(Arg::Noun(kind_group(*c, true)?))),
            Some(Node::En(Ent::Entry(k))) => Ok(Some(Arg::Noun(crate::english::worldread::entry_group(*k)?))),
            Some(Node::En(Ent::Desc { concept, count, qualities, of, given })) => {
                if feel && legend::name_of(*concept) == "Good" {
                    return Ok(Some(Arg::Adj("well")));
                }
                if let Some(w) = adjective(*concept) {
                    return Ok(Some(Arg::Adj(w)));
                }
                if noun_lemma(*concept, false).is_some() {
                    let mut g = self.desc(*concept, *count, qualities, *of, *given, 0)?;
                    if definite {
                        g.det = Det::The;
                    }
                    return Ok(Some(Arg::Noun(g)));
                }
                Err(Gap::NoWord(*concept))
            }
            _ => Err(Gap::Unsupported("a quality that is not a description")),
        }
    }

    /// The verb group from the attributes of the event and the act.
    pub(in super::super) fn verb_group(
        &self,
        lemma: &'static str,
        attrs: &crate::mcl::Attrs,
        negative: bool,
        shape: &Shape,
        command: bool,
    ) -> Result<VerbGroup, Gap> {
        if command {
            return Ok(VerbGroup {
                lemma,
                tense: Tense::Present,
                perfect: false,
                progressive: false,
                passive: false,
                modal: None,
                negative,
            });
        }
        let given = attrs.tense.map(|(t, _)| t);
        let mut tense = match given {
            Some(MTense::Past) => Tense::Past,
            Some(MTense::Future) => Tense::Future,
            Some(MTense::Now) | None => Tense::Present,
        };
        if shape.future && tense == Tense::Present {
            tense = Tense::Future;
        }
        let modal = match attrs.modality {
            Modality::None => shape.modal.clone(),
            Modality::May => Some(Modal::May),
            Modality::Can => Some(Modal::Can),
            Modality::Must => Some(Modal::Must),
            Modality::Should => Some(Modal::Should),
            Modality::Intend => {
                if tense == Tense::Present {
                    tense = Tense::Future;
                }
                None
            }
        };
        let mut perfect = false;
        if modal.is_some() {
            match (tense.clone(), modal.clone()) {
                (Tense::Future, _) => tense = Tense::Present,
                (Tense::Past, Some(Modal::Should | Modal::Must | Modal::May)) => {
                    tense = Tense::Present;
                    perfect = true;
                }
                _ => {}
            }
        }
        let progressive = matches!(attrs.aspect, Some(Aspect::Ongoing | Aspect::DoneOngoing));
        // a done event in the present is the present perfect; in the past it is the simple past, by the convention of
        // the worked lines ("I arrived here in the morning." is past and done), so the plain past perfect has no form
        // yet; done and ongoing is the perfect in both ("I had been waiting.", 6L1)
        if attrs.aspect == Some(Aspect::DoneOngoing) || (attrs.aspect == Some(Aspect::Done) && tense != Tense::Past) {
            perfect = true;
        }
        Ok(VerbGroup { lemma, tense, perfect, progressive, passive: false, modal, negative })
    }
}
