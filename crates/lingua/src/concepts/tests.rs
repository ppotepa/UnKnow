use super::{from_mcl, Concept};
use crate::mcl;

#[test]
fn flour_is_distinct_without_changing_the_villager_vocabulary() {
    assert_eq!(Concept::ALL.len(), 115);
    assert!(!Concept::ALL.contains(&Concept::Flour));
    assert!(Concept::MORE.contains(&Concept::Flour));
    assert_eq!(Concept::Bread.mcl(), mcl::Concept(87));
    assert_eq!(Concept::Wheat.mcl(), mcl::Concept(90));
    assert_eq!(Concept::Flour.mcl(), mcl::Concept(91));
    assert_eq!(Concept::Grain.mcl(), mcl::Concept(158));
    assert_eq!(from_mcl(mcl::Concept(91)), Some(Concept::Flour));
}

#[test]
fn steal_is_its_own_concept_and_not_a_villager_word_of_take() {
    assert_ne!(Concept::Steal.mcl(), Concept::Take.mcl());
    assert_eq!(Concept::Steal.mcl(), mcl::Concept(40));
    assert_eq!(mcl::legend::name_of(Concept::Steal.mcl()), "Steal");
    assert_eq!(from_mcl(mcl::Concept(40)), Some(Concept::Steal));
    assert!(Concept::MORE.contains(&Concept::Steal) && !Concept::ALL.contains(&Concept::Steal));
    assert!(Concept::Steal.is_verb());
    // the legend keeps the theft a kind of taking: `Take` is the view, `Steal` the content
    assert!(mcl::dict::is_a(Concept::Steal.mcl(), Concept::Take.mcl()));
    assert!(!mcl::dict::is_a(Concept::Take.mcl(), Concept::Steal.mcl()));
}
