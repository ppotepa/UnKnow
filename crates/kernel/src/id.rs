//! Typed identifiers.

macro_rules! id_type {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub struct $name(pub u32);

        impl $name {
            /// The id as an index into a vector.
            pub const fn index(self) -> usize {
                self.0 as usize
            }
        }
    };
}

id_type!(/// Identifies a person.
    PersonId);
id_type!(/// Identifies a place.
    PlaceId);
id_type!(/// Identifies a group.
    GroupId);
id_type!(/// Identifies a claim.
    ClaimId);
id_type!(/// Identifies an event.
    EventId);
id_type!(/// Identifies one reservation or agreement.
    CommitmentId);
id_type!(/// Identifies an account independently of where it is logged.
    AccountId);
id_type!(/// Identifies the origin of an observation.
    SourceId);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn index_and_order() {
        assert_eq!(PersonId(7).index(), 7);
        assert!(PlaceId(1) < PlaceId(2));
        assert_eq!(GroupId(3), GroupId(3));
        let mut s = BTreeSet::new();
        s.insert(ClaimId(5));
        s.insert(ClaimId(2));
        assert_eq!(s.iter().next(), Some(&ClaimId(2)));
        let e = EventId(9);
        let f = e;
        assert_eq!(format!("{:?}", f), "EventId(9)");
    }
}
